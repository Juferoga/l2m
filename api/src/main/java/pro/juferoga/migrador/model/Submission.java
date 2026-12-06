package pro.juferoga.migrador.model;

public record Submission<T>(T job, boolean replayed) {
}
