package pro.juferoga.migrador.service;

import jakarta.enterprise.context.ApplicationScoped;
import java.time.Duration;
import java.time.Instant;
import java.util.List;
import java.util.Optional;
import java.util.function.Function;
import java.util.function.Supplier;
import java.util.regex.Pattern;
import pro.juferoga.migrador.exception.IdempotencyConflictException;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.UploadRejectedException;
import pro.juferoga.migrador.model.IdempotencyRecord;
import pro.juferoga.migrador.model.Submission;
import pro.juferoga.migrador.repository.IdempotencyRepository;

@ApplicationScoped
public class IdempotencyService {

    public static final String HEADER = "Idempotency-Key";
    public static final String REPLAYED_HEADER = "Idempotent-Replayed";
    public static final Duration TTL = Duration.ofHours(24);

    private static final Pattern KEY = Pattern.compile("^[A-Za-z0-9._:-]{1,128}$");

    private final IdempotencyRepository repository;

    public IdempotencyService(IdempotencyRepository repository) {
        this.repository = repository;
    }

    public static String validate(String key) {
        if (key == null) {
            return null;
        }
        if (!KEY.matcher(key).matches()) {
            throw new InvalidRequestException("La solicitud no es valida",
                    List.of(HEADER + ": de 1 a 128 caracteres, solo letras, numeros, punto, guion, guion bajo y dos puntos"));
        }
        return key;
    }

    public static String fingerprint(String... parts) {
        StringBuilder canonical = new StringBuilder();
        for (String part : parts) {
            String value = part == null ? "" : part;
            canonical.append(part == null ? -1 : value.length()).append(':').append(value).append('\n');
        }
        return Hashing.sha256Hex(canonical.toString());
    }

    public IdempotencyRecord record(String owner, String key, String requestSha256, String jobId, String kind,
            Instant now) {
        return key == null ? null
                : new IdempotencyRecord(owner, key, requestSha256, jobId, kind, now, now.plus(TTL));
    }

    public <T> Optional<Submission<T>> replay(String owner, String key, String requestSha256, Instant now,
            Function<String, Optional<T>> loader) {
        if (key == null) {
            return Optional.empty();
        }
        return repository.find(owner, key, now).map(found -> {
            if (!found.requestSha256().equals(requestSha256)) {
                throw new UploadRejectedException(422, "idempotency_key_reused", "idempotency_key_reused",
                        "La llave de idempotencia ya se uso con otra solicitud",
                        List.of(HEADER + ": usa una llave nueva para una solicitud distinta"));
            }
            return new Submission<>(loader.apply(found.jobId()).orElseThrow(IdempotencyService::inProgress), true);
        });
    }

    public <T> Submission<T> create(String owner, String key, String requestSha256, Instant now,
            Function<String, Optional<T>> loader, Supplier<T> creator) {
        Optional<Submission<T>> existing = replay(owner, key, requestSha256, now, loader);
        if (existing.isPresent()) {
            return existing.get();
        }
        try {
            return new Submission<>(creator.get(), false);
        } catch (IdempotencyConflictException conflict) {
            return replay(owner, key, requestSha256, now, loader).orElseThrow(IdempotencyService::inProgress);
        }
    }

    private static UploadRejectedException inProgress() {
        return new UploadRejectedException(409, "idempotency_in_progress", "idempotency_in_progress",
                "Otra solicitud con la misma llave de idempotencia se esta procesando",
                List.of(HEADER + ": reintenta en unos segundos"));
    }
}
