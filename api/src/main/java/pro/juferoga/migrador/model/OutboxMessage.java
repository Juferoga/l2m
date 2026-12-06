package pro.juferoga.migrador.model;

public record OutboxMessage(String jobId, String kind, String traceparent) {

    public static final String FILE = "file";
    public static final String PROJECT = "project";

    public static OutboxMessage file(String jobId, String traceparent) {
        return new OutboxMessage(jobId, FILE, traceparent);
    }

    public static OutboxMessage project(String jobId, String traceparent) {
        return new OutboxMessage(jobId, PROJECT, traceparent);
    }

    public boolean project() {
        return PROJECT.equals(kind);
    }
}
