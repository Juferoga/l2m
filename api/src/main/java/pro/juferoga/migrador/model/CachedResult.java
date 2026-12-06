package pro.juferoga.migrador.model;

import com.fasterxml.jackson.databind.JsonNode;

public record CachedResult(JsonNode result, JsonNode metrics) {
}
