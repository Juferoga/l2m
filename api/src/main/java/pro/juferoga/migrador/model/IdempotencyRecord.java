package pro.juferoga.migrador.model;

import java.time.Instant;

public record IdempotencyRecord(String owner, String key, String requestSha256, String jobId, String kind,
        Instant createdAt, Instant expiresAt) {
}
