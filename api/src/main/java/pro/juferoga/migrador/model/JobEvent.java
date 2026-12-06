package pro.juferoga.migrador.model;

import java.time.Instant;

public record JobEvent(String jobId, Instant ts, String phase, String level, String message, Integer durationMs) {
}
