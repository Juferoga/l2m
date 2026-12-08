package pro.juferoga.migrador.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.time.Instant;
import java.util.List;

public record Job(
        String id,
        Instant createdAt,
        Instant updatedAt,
        Instant startedAt,
        Instant finishedAt,
        String status,
        JobRequest request,
        String sourceCode,
        JsonNode metrics,
        JsonNode result,
        String error,
        String traceId,
        boolean cacheHit,
        List<JobEvent> events,
        String owner,
        String ownerName,
        Boolean ownerSelf) {

    public Job(String id, Instant createdAt, Instant updatedAt, Instant startedAt, Instant finishedAt, String status,
            JobRequest request, String sourceCode, JsonNode metrics, JsonNode result, String error, String traceId,
            boolean cacheHit, List<JobEvent> events) {
        this(id, createdAt, updatedAt, startedAt, finishedAt, status, request, sourceCode, metrics, result, error,
                traceId, cacheHit, events, null);
    }

    public Job(String id, Instant createdAt, Instant updatedAt, Instant startedAt, Instant finishedAt, String status,
            JobRequest request, String sourceCode, JsonNode metrics, JsonNode result, String error, String traceId,
            boolean cacheHit, List<JobEvent> events, String owner) {
        this(id, createdAt, updatedAt, startedAt, finishedAt, status, request, sourceCode, metrics, result, error,
                traceId, cacheHit, events, owner, null, null);
    }

    public Job withEvents(List<JobEvent> jobEvents) {
        return new Job(id, createdAt, updatedAt, startedAt, finishedAt, status, request, sourceCode, metrics, result,
                error, traceId, cacheHit, jobEvents, owner, ownerName, ownerSelf);
    }

    public Job withoutDetail() {
        return new Job(id, createdAt, updatedAt, startedAt, finishedAt, status, request, null, metrics, result, error,
                traceId, cacheHit, null, owner, ownerName, ownerSelf);
    }

    public Job withOwner(String jobOwner) {
        return new Job(id, createdAt, updatedAt, startedAt, finishedAt, status, request, sourceCode, metrics, result,
                error, traceId, cacheHit, events, jobOwner, ownerName, ownerSelf);
    }

    public Job withOwnerName(String name) {
        return new Job(id, createdAt, updatedAt, startedAt, finishedAt, status, request, sourceCode, metrics, result,
                error, traceId, cacheHit, events, owner, name, ownerSelf);
    }

    public Job seenBy(String viewer) {
        if (owner == null) {
            return this;
        }
        return new Job(id, createdAt, updatedAt, startedAt, finishedAt, status, request, sourceCode, metrics, result,
                error, traceId, cacheHit, events, EmailMask.mask(owner), ownerName, owner.equals(viewer));
    }

    public boolean terminal() {
        return JobStatus.isTerminal(status);
    }
}
