package pro.juferoga.migrador.service;

import java.nio.file.Path;
import java.time.Duration;
import java.time.ZoneId;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import pro.juferoga.migrador.config.MailConfig;

public record MailSettings(boolean enabled, String apiToken, String fromEmail, String fromName, int dailyCap,
        Path previewDir, String domain, ZoneId zone, int batchSize, int maxAttempts, long baseBackoffMs,
        long maxBackoffMs, long pollMs, Duration projectLookback, Duration retention, String authorUrl) {

    public static final String DEFAULT_FROM = "Legacy2Modern <no-reply@juferoga.pro>";
    public static final ZoneId BOGOTA = ZoneId.of("America/Bogota");
    public static final String DEFAULT_AUTHOR_URL = "https://juferoga.pro/?view=visual";

    private static final Pattern NAMED = Pattern.compile("^\\s*([^<>\\r\\n]*?)\\s*<([^<>\\s]+)>\\s*$");

    public MailSettings {
        if (!MailText.domain(domain)) {
            throw new IllegalStateException("DOMAIN no es un dominio valido");
        }
        if (!MailText.email(fromEmail)) {
            throw new IllegalStateException("MAIL_FROM no tiene un correo valido");
        }
        fromName = MailText.singleLine(fromName, 60);
        if (!MailText.safeUrl(authorUrl)) {
            throw new IllegalStateException("MAIL_AUTHOR_URL debe ser una URL https sin caracteres especiales");
        }
        dailyCap = Math.max(0, dailyCap);
        batchSize = Math.max(1, batchSize);
        maxAttempts = Math.max(1, maxAttempts);
        retention = retention.compareTo(projectLookback) <= 0 ? projectLookback.plusDays(1) : retention;
    }

    public static MailSettings of(MailConfig config) {
        String[] from = parseFrom(config.from());
        return new MailSettings(config.enabled(), config.apiToken().map(String::strip).orElse(""), from[0], from[1],
                config.dailyCap(), config.previewDir().filter(dir -> !dir.isBlank()).map(Path::of).orElse(null),
                config.domain().strip(), BOGOTA, config.batchSize(), config.maxAttempts(), config.baseBackoffMs(),
                config.maxBackoffMs(), config.pollMs(), Duration.ofHours(config.projectLookbackHours()),
                Duration.ofDays(config.retentionDays()), config.authorUrl().strip());
    }

    public static String[] parseFrom(String value) {
        String text = value == null || value.isBlank() ? DEFAULT_FROM : value;
        Matcher matcher = NAMED.matcher(text);
        if (matcher.matches()) {
            return new String[] {matcher.group(2), matcher.group(1)};
        }
        return new String[] {text.strip(), ""};
    }

    public boolean active() {
        return enabled && apiToken != null && !apiToken.isBlank();
    }

    public String baseUrl() {
        return "https://" + domain;
    }

    public long backoffMs(int attempt) {
        long base = Math.max(1, baseBackoffMs);
        int shift = Math.min(Math.max(attempt - 1, 0), 20);
        return Math.min(base << shift, Math.max(base, maxBackoffMs));
    }

    @Override
    public String toString() {
        return "MailSettings[enabled=" + enabled + ", active=" + active() + ", dailyCap=" + dailyCap + "]";
    }
}
