package pro.juferoga.migrador.service;

import io.micrometer.core.instrument.DistributionSummary;
import io.micrometer.core.instrument.MeterRegistry;
import io.micrometer.core.instrument.Timer;
import jakarta.enterprise.context.ApplicationScoped;
import java.time.Duration;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.regex.Pattern;
import pro.juferoga.migrador.model.TelemetryEvent;

@ApplicationScoped
public class TelemetryService {

    public static final String OTHER = "other";
    public static final int MAX_EVENTS = 100;
    public static final int MAX_SERIES = 512;
    public static final double MAX_VALUE = 600_000;

    static final Set<String> EVENTS = Set.of("page_view", "sample_loaded", "migrate_submit", "copy_output",
            "download_output", "project_sample_loaded", "project_submit", "project_download", "idempotency_retry",
            "idempotency_replay", "js_error_type", "js_error_reference", "js_error_range", "js_error_syntax",
            "js_error_chunk", "js_error_http", "js_error_dom", "js_error_other", "js_error_unknown");
    static final Set<String> PAGES = Set.of("inicio", "ingresar", "migrar", "migrar-proyecto", "historial", "detalle",
            "historial-proyectos", "proyecto", "reglas", "metricas", "usuarios", "privacidad");
    static final Set<String> VITALS = Set.of("TTFB", "FCP", "LCP", "CLS", "INP", "FID", "page_ready", "migrate_duration_done",
            "migrate_duration_failed", "project_duration_done", "project_duration_failed");
    static final Set<String> ROUTES = Set.of(
            "GET /health",
            "GET /api/migrations",
            "POST /api/migrations",
            "GET /api/migrations/:id",
            "GET /api/projects",
            "POST /api/projects",
            "GET /api/projects/:id",
            "GET /api/projects/:id/download",
            "GET /api/rules",
            "GET /api/samples",
            "GET /api/samples/projects",
            "GET /api/metrics/summary",
            "GET /api/me",
            "GET /api/users",
            "PUT /api/users/:email/role");

    private static final Pattern ID = Pattern.compile("/P?\\d{8}-(?:[0-9a-f]{16}|[0-9a-f]{8})(?=/|$)");

    private final MeterRegistry registry;
    private final Set<String> series = ConcurrentHashMap.newKeySet();

    public TelemetryService(MeterRegistry registry) {
        this.registry = registry;
    }

    public void record(List<TelemetryEvent> events) {
        if (events == null) {
            return;
        }
        for (TelemetryEvent event : events.subList(0, Math.min(events.size(), MAX_EVENTS))) {
            if (event == null || event.type() == null) {
                continue;
            }
            switch (event.type()) {
                case "event" -> recordEvent(event);
                case "api" -> recordApi(event);
                case "vital" -> recordVital(event);
                default -> {
                }
            }
        }
    }

    int seriesCount() {
        return series.size();
    }

    static String eventName(String name) {
        return name != null && EVENTS.contains(name) ? name : OTHER;
    }

    static String page(String page) {
        return page != null && PAGES.contains(page) ? page : OTHER;
    }

    static String vital(String name) {
        return name != null && VITALS.contains(name) ? name : OTHER;
    }

    static String route(String route) {
        if (route == null) {
            return OTHER;
        }
        int space = route.indexOf(' ');
        if (space <= 0) {
            return OTHER;
        }
        String method = route.substring(0, space).toUpperCase(Locale.ROOT);
        String path = route.substring(space + 1);
        int query = path.indexOf('?');
        if (query >= 0) {
            path = path.substring(0, query);
        }
        int api = path.indexOf("/api/");
        if (api > 0) {
            path = path.substring(api);
        } else if (api < 0 && path.endsWith("/health")) {
            path = "/health";
        }
        if (path.length() > 1 && path.endsWith("/")) {
            path = path.substring(0, path.length() - 1);
        }
        String key = method + " " + ID.matcher(path).replaceAll("/:id");
        return ROUTES.contains(key) ? key : OTHER;
    }

    private static boolean usable(Double value) {
        return value != null && Double.isFinite(value) && value >= 0 && value <= MAX_VALUE;
    }

    private boolean admit(String key) {
        return series.contains(key) || (series.size() < MAX_SERIES && series.add(key));
    }

    private void recordEvent(TelemetryEvent event) {
        String name = eventName(event.name());
        String page = page(event.page());
        if (admit("event|" + name + "|" + page)) {
            registry.counter("migrador.front.events", "event", name, "page", page).increment();
        }
    }

    private void recordApi(TelemetryEvent event) {
        if (!usable(event.value())) {
            return;
        }
        String route = route(event.route());
        if (admit("api|" + route)) {
            Timer.builder("migrador.front.api.latency")
                    .tag("route", route)
                    .publishPercentileHistogram()
                    .register(registry)
                    .record(Duration.ofNanos((long) (event.value() * 1_000_000)));
        }
    }

    private void recordVital(TelemetryEvent event) {
        if (!usable(event.value())) {
            return;
        }
        String metric = vital(event.name());
        String page = page(event.page());
        if (admit("vital|" + metric + "|" + page)) {
            DistributionSummary.builder("migrador.front.web.vital")
                    .tag("metric", metric)
                    .tag("page", page)
                    .publishPercentileHistogram()
                    .minimumExpectedValue(0.001)
                    .maximumExpectedValue(MAX_VALUE)
                    .register(registry)
                    .record(event.value());
        }
    }
}
