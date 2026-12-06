package pro.juferoga.migrador.model;

import com.fasterxml.jackson.annotation.JsonIgnoreProperties;

@JsonIgnoreProperties(ignoreUnknown = true)
public record WorkerInfo(String id, String version, Integer concurrency, String startedAt) {
}
