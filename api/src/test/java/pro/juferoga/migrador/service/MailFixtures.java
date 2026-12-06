package pro.juferoga.migrador.service;

import java.nio.file.Path;
import java.time.Duration;
import java.time.Instant;
import pro.juferoga.migrador.model.MailProject;
import pro.juferoga.migrador.model.MailUser;

public final class MailFixtures {

    public static final String METRICS = "{\"totalMs\":40,\"files\":6,\"linesIn\":420,\"linesOut\":610,"
            + "\"statements\":1180,\"statementsTranslated\":1178,\"rulesApplied\":14,\"warnings\":2,\"coverage\":0.99}";

    private MailFixtures() {
    }

    public static MailSettings settings(boolean enabled, String token, int cap, Path preview) {
        return new MailSettings(enabled, token, "no-reply@juferoga.pro", "Legacy2Modern", cap, preview,
                "migrador.ejemplo.test", MailSettings.BOGOTA, 10, 3, 1000, 60_000, 200, Duration.ofHours(168),
                Duration.ofDays(30), MailSettings.DEFAULT_AUTHOR_URL);
    }

    public static MailSettings settings() {
        return settings(true, "token-de-prueba", 100, null);
    }

    public static MailUser user() {
        return new MailUser("laura.mendez@ejemplo.test", "Laura Méndez", "migrador",
                Instant.parse("2026-12-05T17:42:00Z"));
    }

    public static MailProject project(String status) {
        return new MailProject("20261205-7f3a9c2e41b04d1e", "Cartera de créditos COOP", "cobol", "java", status,
                "laura.mendez@ejemplo.test", METRICS);
    }
}
