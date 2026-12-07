package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ObjectNode;
import java.time.Instant;
import java.util.List;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.model.JobSummaryRow;
import pro.juferoga.migrador.model.ProjectSummaryRow;

class SummaryCalculatorTest {

    private final ObjectMapper mapper = new ObjectMapper();

    @Test
    void percentileUsesCeilIndexOnSortedList() {
        List<Long> values = List.of(10L, 40L, 20L, 30L);
        assertEquals(20, SummaryCalculator.percentile(values, 50));
        assertEquals(40, SummaryCalculator.percentile(values, 95));
        assertEquals(0, SummaryCalculator.percentile(List.of(), 95));
        assertEquals(7, SummaryCalculator.percentile(List.of(7L), 50));
    }

    @Test
    void emptyWindowHasContractShape() {
        ObjectNode summary = SummaryCalculator.summarize(List.of(), mapper);
        assertEquals(0, summary.at("/totals/jobs").asInt());
        for (String field : List.of("done", "failed", "cacheHits", "linesIn", "linesOut", "warnings")) {
            assertEquals(0, summary.at("/totals/" + field).asInt(), field);
        }
        for (String field : List.of("projects", "projectsDone", "projectsFailed")) {
            assertEquals(0, summary.at("/totals/" + field).asInt(), field);
        }
        for (String field : List.of("durationMs", "bySource", "byTarget", "byTargetProjects", "byRule", "byWarning",
                "perDay")) {
            assertFalse(summary.path(field).isMissingNode(), field);
        }
    }

    @Test
    void aggregatesTotalsAndBreakdowns() throws Exception {
        JsonNode doneMetrics = json("{\"totalMs\":4,\"linesIn\":6,\"linesOut\":5,\"warnings\":1}");
        JsonNode doneReport = json("{\"rulesApplied\":[{\"id\":\"COBOL-IF\",\"count\":2},{\"id\":\"COBOL-MOVE\","
                + "\"count\":1}],\"warnings\":[{\"code\":\"COBOL-GOTO\",\"line\":7}]}");
        JsonNode hitMetrics = json("{\"totalMs\":4,\"linesIn\":6,\"linesOut\":5,\"warnings\":0}");
        JsonNode hitReport = json("{\"rulesApplied\":[{\"id\":\"COBOL-IF\",\"count\":1}],\"warnings\":[]}");
        JsonNode failedMetrics = json("{\"totalMs\":5000,\"linesIn\":3}");
        JsonNode queuedMetrics = json("{\"totalMs\":0,\"linesIn\":9}");
        List<JobSummaryRow> rows = List.of(
                new JobSummaryRow("done", Instant.parse("2026-12-03T10:00:00Z"), "cobol", "java", doneMetrics,
                        doneReport, false),
                new JobSummaryRow("done", Instant.parse("2026-12-04T09:00:00Z"), "cobol", "go", hitMetrics,
                        hitReport, true),
                new JobSummaryRow("failed", Instant.parse("2026-12-04T10:00:00Z"), "delphi", "java", failedMetrics,
                        null, false),
                new JobSummaryRow("queued", Instant.parse("2026-12-04T11:00:00Z"), "delphi", "python", queuedMetrics,
                        null, false));

        ObjectNode summary = SummaryCalculator.summarize(rows, mapper);

        assertEquals(4, summary.at("/totals/jobs").asInt());
        assertEquals(2, summary.at("/totals/done").asInt());
        assertEquals(1, summary.at("/totals/failed").asInt());
        assertEquals(1, summary.at("/totals/cacheHits").asInt());
        assertEquals(12, summary.at("/totals/linesIn").asInt());
        assertEquals(10, summary.at("/totals/linesOut").asInt());
        assertEquals(1, summary.at("/totals/warnings").asInt());
        assertEquals(4, summary.at("/durationMs/p50").asLong());
        assertEquals(5000, summary.at("/durationMs/p95").asLong());
        assertEquals(5000, summary.at("/durationMs/max").asLong());
        assertEquals(2, summary.at("/bySource/cobol").asInt());
        assertEquals(2, summary.at("/bySource/delphi").asInt());
        assertEquals(2, summary.at("/byTarget/java").asInt());
        assertEquals(1, summary.at("/byTarget/python").asInt());
        assertEquals(3, summary.at("/byRule/COBOL-IF").asInt());
        assertEquals(1, summary.at("/byRule/COBOL-MOVE").asInt());
        assertEquals(1, summary.at("/byWarning/COBOL-GOTO").asInt());
        assertEquals("2026-12-03", summary.at("/perDay/0/day").asText());
        assertEquals(1, summary.at("/perDay/0/done").asInt());
        assertEquals(3, summary.at("/perDay/1/total").asInt());
        assertEquals(1, summary.at("/perDay/1/done").asInt());
        assertEquals(1, summary.at("/perDay/1/failed").asInt());
    }

    @Test
    void rustTargetIsCountedAndProjectsAreSeparate() {
        JsonNode metrics = mapper.createObjectNode().put("totalMs", 3).put("linesIn", 2);
        List<JobSummaryRow> rows = List.of(
                new JobSummaryRow("done", Instant.parse("2026-12-05T10:00:00Z"), "cobol", "rust", metrics, null, false),
                new JobSummaryRow("done", Instant.parse("2026-12-05T11:00:00Z"), "delphi", "rust", metrics, null,
                        false),
                new JobSummaryRow("failed", Instant.parse("2026-12-05T12:00:00Z"), "cobol", "java", metrics, null,
                        false));
        List<ProjectSummaryRow> projects = List.of(
                new ProjectSummaryRow("done", "java"),
                new ProjectSummaryRow("done", "rust"),
                new ProjectSummaryRow("failed", "go"),
                new ProjectSummaryRow("queued", "java"));

        ObjectNode summary = SummaryCalculator.summarize(rows, projects, mapper);

        assertEquals(2, summary.at("/byTarget/rust").asInt());
        assertEquals(1, summary.at("/byTarget/java").asInt());
        assertEquals(3, summary.at("/totals/jobs").asInt());
        assertEquals(4, summary.at("/totals/projects").asInt());
        assertEquals(2, summary.at("/totals/projectsDone").asInt());
        assertEquals(1, summary.at("/totals/projectsFailed").asInt());
        assertEquals(2, summary.at("/byTargetProjects/java").asInt());
        assertEquals(1, summary.at("/byTargetProjects/rust").asInt());
        assertEquals(1, summary.at("/byTargetProjects/go").asInt());
        assertEquals(3, summary.at("/perDay/0/total").asInt());
    }

    private JsonNode json(String value) throws Exception {
        return mapper.readTree(value);
    }
}
