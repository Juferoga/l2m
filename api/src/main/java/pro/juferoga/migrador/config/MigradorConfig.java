package pro.juferoga.migrador.config;

import io.smallrye.config.ConfigMapping;
import io.smallrye.config.WithDefault;
import io.smallrye.config.WithName;
import java.util.List;
import java.util.Optional;

@ConfigMapping(prefix = "migrador")
public interface MigradorConfig {

    @WithName("cache.summary-ttl")
    @WithDefault("15")
    long summaryTtl();

    @WithName("cache.immutable-ttl")
    @WithDefault("86400")
    long immutableTtl();

    @WithName("queue.max-length")
    @WithDefault("100000")
    long queueMaxLength();

    @WithName("summary.window")
    @WithDefault("1000")
    int summaryWindow();

    @WithName("rate-limit.per-minute")
    @WithDefault("30")
    int rateLimitPerMinute();

    @WithName("rate-limit.max-clients")
    @WithDefault("10000")
    int rateLimitMaxClients();

    @WithName("rate-limit.telemetry-per-minute")
    @WithDefault("120")
    int telemetryRateLimitPerMinute();

    @WithName("rate-limit.journey-per-minute")
    @WithDefault("30")
    int journeyRateLimitPerMinute();

    @WithName("rate-limit.reveal-per-hour")
    @WithDefault("20")
    int revealRateLimitPerHour();

    @WithName("rate-limit.survey-per-hour")
    @WithDefault("10")
    int surveyRateLimitPerHour();

    @WithName("survey.ces.interval-days")
    @WithDefault("30")
    int surveyIntervalDays();

    @WithName("projects.max-concurrent-uploads")
    @WithDefault("4")
    int projectUploadConcurrency();

    @WithName("projects.busy-retry-after")
    @WithDefault("5")
    long projectUploadRetryAfter();

    @WithName("outbox.enabled")
    @WithDefault("true")
    boolean outboxEnabled();

    @WithName("outbox.poll-ms")
    @WithDefault("200")
    long outboxPollMs();

    @WithName("outbox.batch-size")
    @WithDefault("100")
    int outboxBatchSize();

    @WithName("outbox.max-backoff-ms")
    @WithDefault("30000")
    long outboxMaxBackoffMs();

    @WithName("outbox.retention-hours")
    @WithDefault("24")
    long outboxRetentionHours();

    @WithName("outbox.redrive-after-ms")
    @WithDefault("120000")
    long outboxRedriveAfterMs();

    @WithName("outbox.housekeeping-ms")
    @WithDefault("5000")
    long outboxHousekeepingMs();

    @WithName("auth.required")
    @WithDefault("false")
    boolean authRequired();

    @WithName("auth.default-role")
    @WithDefault("migrador")
    String defaultRole();

    @WithName("auth.anonymous-role")
    @WithDefault("migrador")
    String anonymousRole();

    @WithName("auth.admin-emails")
    Optional<List<String>> adminEmails();

    @WithName("auth.role-cache-ttl")
    @WithDefault("15")
    long roleCacheTtl();

    @WithName("auth.touch-interval")
    @WithDefault("300")
    long touchInterval();

    @WithName("auth.id-token.enabled")
    @WithDefault("false")
    boolean idTokenEnabled();

    @WithName("auth.id-token.audience")
    Optional<String> idTokenAudience();

    @WithName("auth.id-token.issuers")
    @WithDefault("https://accounts.google.com,accounts.google.com")
    List<String> idTokenIssuers();

    @WithName("auth.id-token.jwks-url")
    @WithDefault("https://www.googleapis.com/oauth2/v3/certs")
    String idTokenJwksUrl();

    @WithName("auth.id-token.jwks-ttl")
    @WithDefault("3600")
    long idTokenJwksTtl();

    @WithName("retention.enabled")
    @WithDefault("true")
    boolean retentionEnabled();

    @WithName("retention.days")
    @WithDefault("30")
    int retentionDays();

    @WithName("retention.ephemeral-hours")
    @WithDefault("24")
    int retentionEphemeralHours();

    @WithName("retention.batch-size")
    @WithDefault("500")
    int retentionBatchSize();

    @WithName("retention.max-batches")
    @WithDefault("20")
    int retentionMaxBatches();

    @WithName("retention.interval-minutes")
    @WithDefault("60")
    long retentionIntervalMinutes();

    @WithName("audit.hash-key")
    Optional<String> auditHashKey();
}
