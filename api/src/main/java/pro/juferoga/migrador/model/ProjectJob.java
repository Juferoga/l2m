package pro.juferoga.migrador.model;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.time.Instant;
import java.util.List;

public record ProjectJob(
        String id,
        Instant createdAt,
        Instant updatedAt,
        Instant startedAt,
        Instant finishedAt,
        String status,
        ProjectRequest request,
        JsonNode metrics,
        JsonNode result,
        String error,
        String traceId,
        boolean cacheHit,
        List<JobEvent> events,
        String owner,
        String ownerName,
        Boolean ownerSelf) {

    public ProjectJob(String id, Instant createdAt, Instant updatedAt, Instant startedAt, Instant finishedAt,
            String status, ProjectRequest request, JsonNode metrics, JsonNode result, String error, String traceId,
            boolean cacheHit, List<JobEvent> events) {
        this(id, createdAt, updatedAt, startedAt, finishedAt, status, request, metrics, result, error, traceId,
                cacheHit, events, null);
    }

    public ProjectJob(String id, Instant createdAt, Instant updatedAt, Instant startedAt, Instant finishedAt,
            String status, ProjectRequest request, JsonNode metrics, JsonNode result, String error, String traceId,
            boolean cacheHit, List<JobEvent> events, String owner) {
        this(id, createdAt, updatedAt, startedAt, finishedAt, status, request, metrics, result, error, traceId,
                cacheHit, events, owner, null, null);
    }

    public ProjectJob withEvents(List<JobEvent> jobEvents) {
        return new ProjectJob(id, createdAt, updatedAt, startedAt, finishedAt, status, request, metrics, result, error,
                traceId, cacheHit, jobEvents, owner, ownerName, ownerSelf);
    }

    public ProjectJob withoutResult() {
        return new ProjectJob(id, createdAt, updatedAt, startedAt, finishedAt, status, request, metrics, null, error,
                traceId, cacheHit, null, owner, ownerName, ownerSelf);
    }

    public ProjectJob withoutContents() {
        return new ProjectJob(id, createdAt, updatedAt, startedAt, finishedAt, status, request, metrics,
                stripContents(result), error, traceId, cacheHit, null, owner, ownerName, ownerSelf);
    }

    public ProjectJob withOwner(String jobOwner) {
        return new ProjectJob(id, createdAt, updatedAt, startedAt, finishedAt, status, request, metrics, result, error,
                traceId, cacheHit, events, jobOwner, ownerName, ownerSelf);
    }

    public ProjectJob withOwnerName(String name) {
        return new ProjectJob(id, createdAt, updatedAt, startedAt, finishedAt, status, request, metrics, result, error,
                traceId, cacheHit, events, owner, name, ownerSelf);
    }

    public ProjectJob seenBy(String viewer) {
        if (owner == null) {
            return this;
        }
        return new ProjectJob(id, createdAt, updatedAt, startedAt, finishedAt, status, request, metrics, result, error,
                traceId, cacheHit, events, EmailMask.mask(owner), ownerName, owner.equals(viewer));
    }

    public boolean terminal() {
        return JobStatus.isTerminal(status);
    }

    static JsonNode stripContents(JsonNode result) {
        if (result == null || !result.isObject()) {
            return result;
        }
        ObjectNode copy = ((ObjectNode) result).deepCopy();
        JsonNode files = copy.get("files");
        if (files != null && files.isArray()) {
            files.forEach(file -> {
                if (file.isObject()) {
                    ((ObjectNode) file).remove("content");
                }
            });
        }
        return copy;
    }
}
