package pro.juferoga.migrador.service;

import io.opentelemetry.api.trace.Span;
import io.opentelemetry.api.trace.SpanContext;
import java.util.Optional;

public final class TraceContext {

    private TraceContext() {
    }

    public static Optional<String> currentTraceparent() {
        SpanContext context = Span.current().getSpanContext();
        if (!context.isValid()) {
            return Optional.empty();
        }
        String flags = context.isSampled() ? "01" : "00";
        return Optional.of("00-" + context.getTraceId() + "-" + context.getSpanId() + "-" + flags);
    }

    public static Optional<String> currentTraceId() {
        SpanContext context = Span.current().getSpanContext();
        return context.isValid() ? Optional.of(context.getTraceId()) : Optional.empty();
    }
}
