package pro.juferoga.migrador.model;

public record HealthStatus(String status, boolean db, boolean cache, int workers) {
}
