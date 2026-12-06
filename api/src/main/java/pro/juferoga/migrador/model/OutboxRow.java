package pro.juferoga.migrador.model;

public record OutboxRow(long id, OutboxMessage message, int attempts) {
}
