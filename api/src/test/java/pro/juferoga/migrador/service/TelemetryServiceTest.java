package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import io.micrometer.core.instrument.Meter;
import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.util.ArrayList;
import java.util.List;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.model.TelemetryEvent;

class TelemetryServiceTest {

    private final SimpleMeterRegistry registry = new SimpleMeterRegistry();
    private final TelemetryService telemetry = new TelemetryService(registry);

    @Test
    void knownNamesAreKeptAndUnknownOnesBecomeOther() {
        telemetry.record(List.of(
                new TelemetryEvent("event", "migrate_submit", "migrar", null, null),
                new TelemetryEvent("event", "inventado_123", "pagina-rara", null, null),
                new TelemetryEvent("vital", "LCP", null, null, 1200.0),
                new TelemetryEvent("vital", "XYZ", null, null, 3.0)));
        assertEquals(1.0, registry.counter("migrador.front.events", "event", "migrate_submit", "page", "migrar")
                .count());
        assertEquals(1.0, registry.counter("migrador.front.events", "event", "other", "page", "other").count());
        assertNotNull(registry.find("migrador.front.web.vital").tag("metric", "LCP").summary());
        assertNotNull(registry.find("migrador.front.web.vital").tag("metric", "other").summary());
        assertNull(registry.find("migrador.front.web.vital").tag("metric", "XYZ").summary());
    }

    @Test
    void vitalsCarryTheirPageAndFunnelDurations() {
        telemetry.record(List.of(
                new TelemetryEvent("vital", "page_ready", "privacidad", null, 340.0),
                new TelemetryEvent("vital", "migrate_duration_done", "migrar", null, 599_000.0),
                new TelemetryEvent("event", "js_error_chunk", "inicio", null, null)));
        assertNotNull(registry.find("migrador.front.web.vital").tag("metric", "page_ready").tag("page", "privacidad")
                .summary());
        assertEquals(599_000.0, registry.find("migrador.front.web.vital").tag("metric", "migrate_duration_done")
                .summary().max());
        assertEquals(1.0, registry.counter("migrador.front.events", "event", "js_error_chunk", "page", "inicio")
                .count());
        assertEquals("PUT /api/users/:email/role", TelemetryService.route("PUT /api/users/:email/role"));
    }

    @Test
    void routesAreNormalizedToAClosedSet() {
        assertEquals("GET /api/migrations/:id", TelemetryService.route("GET /api/migrations/20261204-1a2b3c4d"));
        assertEquals("GET /api/projects/:id/download",
                TelemetryService.route("get /api/projects/P20261204-1a2b3c4d5e6f7a8b/download"));
        assertEquals("GET /api/migrations", TelemetryService.route("GET https://app.ejemplo.test/api/migrations?limit=5"));
        assertEquals("POST /api/projects", TelemetryService.route("POST /api/projects/"));
        assertEquals("GET /health", TelemetryService.route("GET /health"));
        assertEquals(TelemetryService.OTHER, TelemetryService.route("GET /api/migrations/cualquier-cosa"));
        assertEquals(TelemetryService.OTHER, TelemetryService.route("DELETE /api/migrations"));
        assertEquals(TelemetryService.OTHER, TelemetryService.route("/api/rules"));
        assertEquals(TelemetryService.OTHER, TelemetryService.route(null));
    }

    @Test
    void seriesStayBoundedUnderHostileInput() {
        for (int batch = 0; batch < 100; batch++) {
            List<TelemetryEvent> events = new ArrayList<>();
            for (int i = 0; i < 100; i++) {
                String unique = "x" + batch + "_" + i;
                events.add(new TelemetryEvent("api", null, null, "GET /api/" + unique, 5.0));
                events.add(new TelemetryEvent("event", unique, unique, null, null));
                events.add(new TelemetryEvent("vital", unique, null, null, 1.0));
            }
            telemetry.record(events);
        }
        List<Meter> meters = registry.getMeters();
        assertTrue(meters.size() <= 3, String.valueOf(meters.size()));
        assertTrue(telemetry.seriesCount() <= TelemetryService.MAX_SERIES);
        assertEquals(3300.0, registry.counter("migrador.front.events", "event", "other", "page", "other").count());
    }

    @Test
    void invalidValuesAreIgnored() {
        telemetry.record(List.of(
                new TelemetryEvent("api", null, null, "GET /api/rules", Double.NaN),
                new TelemetryEvent("api", null, null, "GET /api/rules", Double.POSITIVE_INFINITY),
                new TelemetryEvent("api", null, null, "GET /api/rules", -1.0),
                new TelemetryEvent("api", null, null, "GET /api/rules", 1e12),
                new TelemetryEvent("vital", "CLS", null, null, null)));
        assertTrue(registry.getMeters().isEmpty());
        telemetry.record(null);
    }

    @Test
    void onlyTheFirstHundredEventsOfABatchCount() {
        List<TelemetryEvent> events = new ArrayList<>();
        for (int i = 0; i < 150; i++) {
            events.add(new TelemetryEvent("event", "page_view", "migrar", null, null));
        }
        telemetry.record(events);
        assertEquals(100.0, registry.counter("migrador.front.events", "event", "page_view", "page", "migrar").count());
    }
}
