package pro.juferoga.migrador.model;

public record OutboxCandidate(long id, String jobId, String streamId) {
}
