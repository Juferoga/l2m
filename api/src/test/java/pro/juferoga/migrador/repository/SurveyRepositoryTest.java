package pro.juferoga.migrador.repository;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.time.Duration;
import java.time.Instant;
import java.time.LocalDate;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.DataAccessException;
import pro.juferoga.migrador.model.SurveyComment;
import pro.juferoga.migrador.model.SurveyContext;
import pro.juferoga.migrador.model.SurveyEntry;
import pro.juferoga.migrador.model.SurveyOutcome;
import pro.juferoga.migrador.model.SurveyPair;

class SurveyRepositoryTest {

    private static final Instant NOW = Instant.parse("2026-12-08T10:41:27.315Z");
    private static final Instant SINCE = NOW.minus(Duration.ofDays(30));
    private static final String ANA = "ana@ejemplo.test";
    private static final SurveyContext COBOL_JAVA = new SurveyContext("cobol", "java", "file", false, "<5s", "3.2.0");

    private final H2Database database = H2Database.create();
    private final SurveyRepository repository = new SurveyRepository(database.dataSource());

    private static SurveyEntry entry(int score, String comment, SurveyContext context) {
        return new SurveyEntry(score, comment, context);
    }

    private void answer(String email, int score, String comment, SurveyContext context, Instant at) {
        assertTrue(repository.offer(email, "ces", 1, SurveyOutcome.ANSWERED, entry(score, comment, context), at,
                at.minus(Duration.ofDays(30))));
    }

    @Test
    void anAnswerKeepsTheOfferPerUserAndTheResponseWithoutTheEmail() {
        assertEquals(Optional.empty(), repository.lastOffer(ANA, "ces"));
        answer(ANA, 6, "Fácil", COBOL_JAVA, NOW);

        assertEquals(Optional.of(NOW), repository.lastOffer(ANA, "ces"));
        assertEquals("answered", database.text("SELECT status FROM user_journey WHERE kind = 'survey'"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM survey_response"));
        assertEquals("2026-12-08", database.text("SELECT created_on FROM survey_response"));
        assertEquals("cobol|java|file|<5s|3.2.0", database.text("SELECT source_language || '|' || "
                + "target_language || '|' || kind || '|' || duration_bucket || '|' || engine_version "
                + "FROM survey_response"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM survey_response WHERE cached = FALSE AND score = 6 "
                + "AND comment = 'Fácil'"));
        assertEquals(0, database.count("SELECT COUNT(*) FROM user_journey WHERE kind = 'tour'"));
    }

    @Test
    void aDismissalOnlyTouchesTheOffer() {
        assertTrue(repository.offer(ANA, "ces", 1, SurveyOutcome.DISMISSED, null, NOW, SINCE));
        assertEquals("dismissed", database.text("SELECT status FROM user_journey WHERE email = '" + ANA + "'"));
        assertEquals(0, database.count("SELECT COUNT(*) FROM survey_response"));
        assertEquals(1, repository.dismissed("ces", 1));
    }

    @Test
    void aRecentOfferBlocksTheNextOneUntilTheIntervalPasses() {
        assertTrue(repository.offer(ANA, "ces", 1, SurveyOutcome.DISMISSED, null, NOW, SINCE));
        Instant soon = NOW.plus(Duration.ofDays(29));
        assertFalse(repository.offer(ANA, "ces", 1, SurveyOutcome.ANSWERED, entry(7, null, COBOL_JAVA), soon,
                soon.minus(Duration.ofDays(30))));
        assertEquals(0, database.count("SELECT COUNT(*) FROM survey_response"));
        assertEquals(Optional.of(NOW), repository.lastOffer(ANA, "ces"));

        Instant later = NOW.plus(Duration.ofDays(31));
        assertTrue(repository.offer(ANA, "ces", 1, SurveyOutcome.ANSWERED, entry(7, null, COBOL_JAVA), later,
                later.minus(Duration.ofDays(30))));
        assertEquals(Optional.of(later), repository.lastOffer(ANA, "ces"));
        assertEquals("answered", database.text("SELECT status FROM user_journey WHERE email = '" + ANA + "'"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM user_journey"));
        assertEquals(0, repository.dismissed("ces", 1));
    }

    @Test
    void summaryQueriesGroupByScorePairAndDay() {
        SurveyContext delphiGo = new SurveyContext("delphi", "go", "project", true, ">2m", null);
        for (int i = 0; i < 5; i++) {
            answer("c" + i + "@ejemplo.test", 4 + i % 2, null, COBOL_JAVA, NOW);
        }
        answer("d1@ejemplo.test", 2, "Difícil", delphiGo, NOW.minus(Duration.ofDays(2)));
        answer("d2@ejemplo.test", 7, "Muy fácil", delphiGo, NOW);
        answer("otra@ejemplo.test", 1, null, COBOL_JAVA, NOW);
        database.update("UPDATE survey_response SET version = 2 WHERE score = 1");

        assertEquals(Map.of(2, 1L, 4, 3L, 5, 2L, 7, 1L), repository.distribution("ces", 1));
        assertEquals(List.of(new SurveyPair("cobol", "java", 5, 4.4)), repository.pairs("ces", 1, 5));
        assertEquals(2, repository.pairs("ces", 1, 2).size());
        assertEquals(List.of(new SurveyComment(LocalDate.parse("2026-12-08"), 7, "Muy fácil"),
                new SurveyComment(LocalDate.parse("2026-12-06"), 2, "Difícil")), repository.comments("ces", 1, 20));
        assertEquals(1, repository.comments("ces", 1, 1).size());
        assertEquals(Map.of(), repository.distribution("otra", 1));
    }

    @Test
    void failuresSurfaceAsDataAccess() {
        database.execute("DROP TABLE survey_response");
        assertThrows(DataAccessException.class, () -> repository.offer(ANA, "ces", 1, SurveyOutcome.ANSWERED,
                entry(5, null, COBOL_JAVA), NOW, SINCE));
        assertEquals(0, database.count("SELECT COUNT(*) FROM user_journey"));
        assertThrows(DataAccessException.class, () -> repository.distribution("ces", 1));
        database.execute("DROP TABLE user_journey");
        assertThrows(DataAccessException.class, () -> repository.lastOffer(ANA, "ces"));
    }
}
