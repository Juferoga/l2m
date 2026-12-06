package pro.juferoga.migrador.config;

import io.smallrye.config.ConfigMapping;
import io.smallrye.config.WithDefault;
import io.smallrye.config.WithName;
import java.util.Optional;

@ConfigMapping(prefix = "migrador.mail")
public interface MailConfig {

    @WithDefault("true")
    boolean enabled();

    @WithName("api-token")
    Optional<String> apiToken();

    @WithDefault("Legacy2Modern <no-reply@juferoga.pro>")
    String from();

    @WithName("daily-cap")
    @WithDefault("100")
    int dailyCap();

    @WithName("preview-dir")
    Optional<String> previewDir();

    @WithDefault("localhost")
    String domain();

    @WithDefault("https://send.api.mailtrap.io/api/send")
    String endpoint();

    @WithName("timeout-ms")
    @WithDefault("10000")
    long timeoutMs();

    @WithName("poll-ms")
    @WithDefault("2000")
    long pollMs();

    @WithName("batch-size")
    @WithDefault("5")
    int batchSize();

    @WithName("max-attempts")
    @WithDefault("10")
    int maxAttempts();

    @WithName("base-backoff-ms")
    @WithDefault("2000")
    long baseBackoffMs();

    @WithName("max-backoff-ms")
    @WithDefault("900000")
    long maxBackoffMs();

    @WithName("project-lookback-hours")
    @WithDefault("168")
    long projectLookbackHours();

    @WithName("author-url")
    @WithDefault("https://juferoga.pro/?view=visual")
    String authorUrl();

    @WithName("retention-days")
    @WithDefault("30")
    long retentionDays();
}
