package pro.juferoga.migrador.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.time.Instant;

public record JobSummaryRow(String status, Instant createdAt, String sourceLanguage, String targetLanguage,
        JsonNode metrics, JsonNode report, boolean cacheHit) {
}
