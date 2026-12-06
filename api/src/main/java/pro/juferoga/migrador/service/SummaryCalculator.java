package pro.juferoga.migrador.service;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.time.ZoneOffset;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import pro.juferoga.migrador.model.JobStatus;
import pro.juferoga.migrador.model.JobSummaryRow;
import pro.juferoga.migrador.model.ProjectSummaryRow;

public final class SummaryCalculator {

    private SummaryCalculator() {
    }

    public static long percentile(List<Long> values, double p) {
        if (values.isEmpty()) {
            return 0;
        }
        List<Long> sorted = new ArrayList<>(values);
        sorted.sort(Long::compare);
        int index = Math.min(sorted.size() - 1, (int) Math.ceil(p / 100.0 * sorted.size()) - 1);
        return sorted.get(Math.max(0, index));
    }

    public static ObjectNode summarize(List<JobSummaryRow> jobs, ObjectMapper mapper) {
        return summarize(jobs, List.of(), mapper);
    }

    public static ObjectNode summarize(List<JobSummaryRow> jobs, List<ProjectSummaryRow> projects,
            ObjectMapper mapper) {
        String done = JobStatus.DONE.value();
        String failed = JobStatus.FAILED.value();
        List<Long> durations = new ArrayList<>();
        Map<String, Long> bySource = new TreeMap<>();
        Map<String, Long> byTarget = new TreeMap<>();
        Map<String, Long> byRule = new TreeMap<>();
        Map<String, Long> byWarning = new TreeMap<>();
        Map<String, long[]> perDay = new TreeMap<>();
        long doneCount = 0;
        long failedCount = 0;
        long cacheHits = 0;
        long linesIn = 0;
        long linesOut = 0;
        long warnings = 0;
        for (JobSummaryRow job : jobs) {
            bySource.merge(String.valueOf(job.sourceLanguage()), 1L, Long::sum);
            byTarget.merge(String.valueOf(job.targetLanguage()), 1L, Long::sum);
            long[] day = perDay.computeIfAbsent(job.createdAt().atOffset(ZoneOffset.UTC).toLocalDate().toString(),
                    key -> new long[3]);
            day[0]++;
            if (job.cacheHit()) {
                cacheHits++;
            }
            if (failed.equals(job.status())) {
                failedCount++;
                day[2]++;
            }
            if (JobStatus.isTerminal(job.status()) && !job.cacheHit()) {
                durations.add(longOf(job.metrics(), "totalMs"));
            }
            if (!done.equals(job.status())) {
                continue;
            }
            doneCount++;
            day[1]++;
            linesIn += longOf(job.metrics(), "linesIn");
            linesOut += longOf(job.metrics(), "linesOut");
            warnings += longOf(job.metrics(), "warnings");
            JsonNode report = job.report();
            if (report == null) {
                continue;
            }
            for (JsonNode rule : report.path("rulesApplied")) {
                String id = rule.path("id").asText("");
                if (!id.isEmpty()) {
                    byRule.merge(id, Math.max(1L, rule.path("count").asLong(1)), Long::sum);
                }
            }
            for (JsonNode warning : report.path("warnings")) {
                String code = warning.path("code").asText("");
                if (!code.isEmpty()) {
                    byWarning.merge(code, 1L, Long::sum);
                }
            }
        }

        ObjectNode summary = mapper.createObjectNode();
        ObjectNode totals = summary.putObject("totals");
        totals.put("jobs", jobs.size());
        totals.put("done", doneCount);
        totals.put("failed", failedCount);
        totals.put("cacheHits", cacheHits);
        totals.put("linesIn", linesIn);
        totals.put("linesOut", linesOut);
        totals.put("warnings", warnings);
        Map<String, Long> byTargetProjects = new TreeMap<>();
        long projectsDone = 0;
        long projectsFailed = 0;
        for (ProjectSummaryRow project : projects) {
            byTargetProjects.merge(String.valueOf(project.targetLanguage()), 1L, Long::sum);
            if (done.equals(project.status())) {
                projectsDone++;
            } else if (failed.equals(project.status())) {
                projectsFailed++;
            }
        }
        totals.put("projects", projects.size());
        totals.put("projectsDone", projectsDone);
        totals.put("projectsFailed", projectsFailed);

        ObjectNode duration = summary.putObject("durationMs");
        duration.put("p50", percentile(durations, 50));
        duration.put("p95", percentile(durations, 95));
        duration.put("max", durations.stream().mapToLong(Long::longValue).max().orElse(0));

        bySource.forEach(summary.putObject("bySource")::put);
        byTarget.forEach(summary.putObject("byTarget")::put);
        byTargetProjects.forEach(summary.putObject("byTargetProjects")::put);
        byRule.forEach(summary.putObject("byRule")::put);
        byWarning.forEach(summary.putObject("byWarning")::put);

        ArrayNode days = summary.putArray("perDay");
        perDay.forEach((day, counts) -> {
            ObjectNode node = days.addObject();
            node.put("day", day);
            node.put("total", counts[0]);
            node.put("done", counts[1]);
            node.put("failed", counts[2]);
        });
        return summary;
    }

    private static long longOf(JsonNode node, String field) {
        return node == null ? 0 : node.path(field).asLong(0);
    }
}
