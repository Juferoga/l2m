package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;

import com.fasterxml.jackson.databind.ObjectMapper;
import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.LocalDate;
import java.time.ZoneOffset;
import java.util.List;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.ConflictException;
import pro.juferoga.migrador.exception.ForbiddenException;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.exception.UnauthenticatedException;
import pro.juferoga.migrador.model.Identity;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.model.SurveyAnswer;
import pro.juferoga.migrador.model.SurveyComment;
import pro.juferoga.migrador.model.SurveyPair;
import pro.juferoga.migrador.model.SurveyState;
import pro.juferoga.migrador.model.SurveySummary;
import pro.juferoga.migrador.repository.H2Database;
import pro.juferoga.migrador.repository.JobRepository;
import pro.juferoga.migrador.repository.ProjectRepository;
import pro.juferoga.migrador.repository.SurveyRepository;

class SurveyServiceTest {

    private static final Instant NOW = Instant.parse("2026-12-08T10:00:00.123456Z");
    private static final Duration INTERVAL = Duration.ofDays(30);
    private static final Identity ANA = new Identity("ana@ejemplo.test", Role.MIGRADOR, true, "Ana");
    private static final Identity RAIZ = new Identity("raiz@ejemplo.test", Role.ADMIN, true, null);
    private static final Identity LUIS = new Identity("luis@ejemplo.test", Role.AUDITOR, true, null);
    private static final String RESULT = "{\"engineVersion\":\"3.2.0\",\"fileName\":\"Valida.java\"}";

    private final H2Database database = H2Database.create();
    private final SimpleMeterRegistry registry = new SimpleMeterRegistry();
    private final ObjectMapper mapper = new ObjectMapper();
    private final SurveyService service = service(NOW);

    private SurveyService service(Instant now) {
        return new SurveyService(new SurveyRepository(database.dataSource()),
                new JobRepository(database.dataSource(), mapper), new ProjectRepository(database.dataSource(), mapper),
                registry, Clock.fixed(now, ZoneOffset.UTC), INTERVAL);
    }

    private void job(String id, String owner, String status, String target, Instant finishedAt, boolean cached) {
        database.update("INSERT INTO migration_job (id, created_at, updated_at, finished_at, status, source_language, "
                + "target_language, code_sha256, source_code, metrics_json, result_json, cache_hit, owner) "
                + "VALUES (?, ?, ?, ?, ?, 'cobol', ?, 'x', 'x', '{\"totalMs\":3}', ?, ?, ?)", id, NOW, NOW,
                finishedAt, status, target, RESULT, cached, owner);
    }

    private void project(String id, String owner, String status, String metrics) {
        database.update("INSERT INTO project_job (id, created_at, updated_at, status, source_language, "
                + "target_language, project_name, archive_sha256, files_json, metrics_json, result_json, owner) "
                + "VALUES (?, ?, ?, ?, 'delphi', 'go', 'p', 'x', '[]', ?, '{\"engineVersion\":\"3.2.0 beta\"}', ?)",
                id, NOW, NOW, status, metrics, owner);
    }

    private static SurveyAnswer answered(int score, String comment, String jobId) {
        return new SurveyAnswer(1, "answered", score, comment, jobId, null);
    }

    private static SurveyAnswer dismissed(String projectId) {
        return new SurveyAnswer(1, "dismissed", null, null, null, projectId);
    }

    private static Identity migrador(String email) {
        return new Identity(email, Role.MIGRADOR, true, null);
    }

    private void answer(String email, int score, String comment, String target) {
        String id = "m-" + email;
        job(id, email, "done", target, NOW, false);
        service.respond(migrador(email), "ces", answered(score, comment, id));
    }

    private double responses(String outcome) {
        return registry.counter(SurveyService.RESPONSES_METRIC, "survey", "ces", "outcome", outcome).count();
    }

    @Test
    void itIsDueForWritersWithoutARecentOffer() {
        Identity anonymous = new Identity("anonymous", Role.MIGRADOR, false, null);
        assertEquals(new SurveyState(true), service.ces(ANA));
        assertEquals(new SurveyState(true), service.ces(RAIZ));
        assertEquals(new SurveyState(false), service.ces(LUIS));
        assertEquals(new SurveyState(false), service.ces(anonymous));

        project("P1", ANA.user(), "done", "{\"totalMs\":10}");
        service.respond(ANA, "ces", dismissed("P1"));
        assertEquals(new SurveyState(false), service.ces(ANA));
        assertEquals(new SurveyState(false), service(NOW.plus(INTERVAL).minusMillis(1)).ces(ANA));
        assertEquals(new SurveyState(true), service(NOW.plus(INTERVAL)).ces(ANA));
        assertEquals(new SurveyState(true), service.ces(RAIZ));
    }

    @Test
    void anAnswerTakesItsContextFromTheJobAndNeverItsIdOrEmail() {
        job("m1", ANA.user(), "done", "java", NOW.plusSeconds(12), true);
        service.respond(ANA, "ces", answered(6, "  El reporte\u0007 ayudó \n", "m1"));

        assertEquals(1, database.count("SELECT COUNT(*) FROM survey_response WHERE survey_key = 'ces' AND version = 1 "
                + "AND score = 6 AND source_language = 'cobol' AND target_language = 'java' AND kind = 'file' "
                + "AND cached = TRUE AND duration_bucket = '5-30s' AND engine_version = '3.2.0' "
                + "AND created_on = DATE '2026-12-08'"));
        assertEquals("El reporte ayudó", database.text("SELECT comment FROM survey_response"));
        assertEquals("answered", database.text("SELECT status FROM user_journey WHERE kind = 'survey'"));
        assertEquals(1.0, responses("answered"));
        assertEquals(0.0, responses("dismissed"));
    }

    @Test
    void aProjectWithoutFinishTimeUsesTheEngineDurationAndDropsAnOddVersion() {
        project("P1", ANA.user(), "done", "{\"totalMs\":200000}");
        service.respond(ANA, "ces", new SurveyAnswer(1, "answered", 3, "", null, "P1"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM survey_response WHERE kind = 'project' "
                + "AND source_language = 'delphi' AND target_language = 'go' AND duration_bucket = '>2m' "
                + "AND engine_version IS NULL AND comment IS NULL AND cached = FALSE"));
    }

    @Test
    void aDismissalCountsAsAnOfferButStoresNoResponse() {
        project("P1", RAIZ.user(), "done", "{}");
        service.respond(RAIZ, "ces", new SurveyAnswer(1, "dismissed", null, "ignorado", null, "P1"));
        assertEquals(0, database.count("SELECT COUNT(*) FROM survey_response"));
        assertEquals("dismissed", database.text("SELECT status FROM user_journey WHERE kind = 'survey'"));
        assertEquals(1.0, responses("dismissed"));

        ConflictException again = assertThrows(ConflictException.class,
                () -> service.respond(RAIZ, "ces", dismissed("P1")));
        assertEquals("survey_not_due", again.code());
        assertEquals(1.0, responses("dismissed"));
    }

    @Test
    void theAnswerShapeIsValidatedBeforeLookingAtTheTarget() {
        for (SurveyAnswer invalid : List.of(new SurveyAnswer(1, "answered", null, null, "m1", null),
                new SurveyAnswer(1, "dismissed", 4, null, "m1", null),
                new SurveyAnswer(1, "answered", 4, null, "m1", "P1"),
                new SurveyAnswer(1, "dismissed", null, null, null, null),
                new SurveyAnswer(2, "answered", 4, null, "m1", null))) {
            assertThrows(InvalidRequestException.class, () -> service.respond(ANA, "ces", invalid), invalid.toString());
        }
        InvalidRequestException both = assertThrows(InvalidRequestException.class, () -> service.respond(ANA, "ces",
                new SurveyAnswer(2, "dismissed", 3, null, null, null)));
        assertEquals(List.of("version: debe ser 1", "score: no va con dismissed",
                "jobId, projectId: debe venir exactamente uno"), both.details());
        assertEquals(0, database.count("SELECT COUNT(*) FROM user_journey"));
    }

    @Test
    void onlyOwnFinishedTargetsCount() {
        job("ajeno", "otra@ejemplo.test", "done", "java", NOW, false);
        job("corre", ANA.user(), "running", "java", null, false);
        project("falla", ANA.user(), "failed", "{}");
        for (String id : List.of("ajeno", "no-existe")) {
            NotFoundException missing = assertThrows(NotFoundException.class,
                    () -> service.respond(ANA, "ces", answered(5, null, id)));
            assertEquals("survey_target_not_found", missing.code());
        }
        assertEquals("survey_target_not_found", assertThrows(NotFoundException.class,
                () -> service.respond(ANA, "ces", dismissed("no-existe"))).code());
        assertEquals("survey_target_not_done", assertThrows(ConflictException.class,
                () -> service.respond(ANA, "ces", answered(5, null, "corre"))).code());
        assertEquals("survey_target_not_done", assertThrows(ConflictException.class,
                () -> service.respond(ANA, "ces", dismissed("falla"))).code());
        assertEquals(0, database.count("SELECT COUNT(*) FROM user_journey"));
        assertEquals(new SurveyState(true), service.ces(ANA));
    }

    @Test
    void callersAndSurveysAreChecked() {
        job("m1", ANA.user(), "done", "java", NOW, false);
        Identity anonymous = new Identity("anonymous", Role.MIGRADOR, false, null);
        assertThrows(UnauthenticatedException.class, () -> service.respond(anonymous, "ces", answered(5, null, "m1")));
        assertThrows(ForbiddenException.class, () -> service.respond(LUIS, "ces", answered(5, null, "m1")));
        NotFoundException unknown = assertThrows(NotFoundException.class,
                () -> service.respond(ANA, "nps", answered(5, null, "m1")));
        assertEquals("not_found", unknown.code());
        assertThrows(NotFoundException.class, () -> service.summary("nps"));
        assertThrows(NotFoundException.class, () -> service.summary(null));
        assertEquals(0, database.count("SELECT COUNT(*) FROM user_journey"));
    }

    @Test
    void belowFiveResponsesOnlyTheCountersShow() {
        for (int i = 0; i < 4; i++) {
            answer("u" + i + "@ejemplo.test", 6, "comentario " + i, "java");
        }
        project("P1", ANA.user(), "done", "{}");
        service.respond(ANA, "ces", dismissed("P1"));
        assertEquals(new SurveySummary(1, 4, 1, null, null, null, List.of(), List.of()), service.summary("ces"));
    }

    @Test
    void fromFiveResponsesTheSummaryShowsScoresPairsAndComments() {
        int[] scores = {7, 6, 5, 2, 1};
        for (int i = 0; i < scores.length; i++) {
            answer("j" + i + "@ejemplo.test", scores[i], i == 3 ? "Me costó" : null, "java");
        }
        answer("n0@ejemplo.test", 7, null, "node");
        SurveySummary summary = service.summary("ces");
        assertEquals(6, summary.responses());
        assertEquals(0, summary.dismissed());
        assertEquals(4.7, summary.score());
        assertEquals(0.67, summary.easy());
        assertEquals(List.of(1L, 1L, 0L, 0L, 1L, 1L, 2L), summary.distribution());
        assertEquals(List.of(new SurveyPair("cobol", "java", 5, 4.2)), summary.pairs());
        assertEquals(List.of(new SurveyComment(LocalDate.parse("2026-12-08"), 2, "Me costó")), summary.comments());
    }

    @Test
    void aBrokenStoreDoesNotBreakMe() {
        database.execute("DROP TABLE user_journey");
        assertEquals(new SurveyState(false), service.ces(ANA));
    }

    @Test
    void durationsFallInFourBuckets() {
        assertEquals("<5s", SurveyService.bucket(0));
        assertEquals("<5s", SurveyService.bucket(4_999));
        assertEquals("5-30s", SurveyService.bucket(5_000));
        assertEquals("5-30s", SurveyService.bucket(29_999));
        assertEquals("30s-2m", SurveyService.bucket(30_000));
        assertEquals("30s-2m", SurveyService.bucket(119_999));
        assertEquals(">2m", SurveyService.bucket(120_000));
    }

    @Test
    void elapsedPrefersWallTimeAndCommentsLoseControlCharacters() throws Exception {
        assertEquals(12_000, SurveyService.elapsed(NOW, NOW.plusSeconds(12), mapper.readTree("{\"totalMs\":3}")));
        assertEquals(3, SurveyService.elapsed(NOW, null, mapper.readTree("{\"totalMs\":3}")));
        assertEquals(0, SurveyService.elapsed(null, null, null));
        assertEquals("3.2.0", SurveyService.engineVersion(mapper.readTree(RESULT)));
        assertNull(SurveyService.engineVersion(mapper.readTree("{\"engineVersion\":7}")));
        assertNull(SurveyService.engineVersion(null));
        assertEquals("línea uno\nlínea dos", SurveyService.comment(" línea uno\nlínea\t dos\u0000 "));
        assertNull(SurveyService.comment("  \u0007 "));
        assertNull(SurveyService.comment(null));
    }
}
