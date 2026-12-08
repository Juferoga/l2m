package pro.juferoga.migrador.service;

import io.micrometer.core.instrument.MeterRegistry;
import jakarta.enterprise.context.ApplicationScoped;
import java.time.Clock;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.regex.Pattern;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.exception.ForbiddenException;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.model.AppUser;
import pro.juferoga.migrador.model.Identity;
import pro.juferoga.migrador.model.JourneyState;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.RevealedEmail;
import pro.juferoga.migrador.model.UserActivity;
import pro.juferoga.migrador.model.UserView;
import pro.juferoga.migrador.repository.UserRepository;

@ApplicationScoped
public class UserAdministration {

    public static final String REVEALED_METRIC = "migrador.users.revealed";
    public static final String REVEAL_FORBIDDEN = "reveal_forbidden";
    public static final int MAX_QUERY = 100;

    private static final Logger LOG = Logger.getLogger(UserAdministration.class);
    private static final Pattern PUBLIC_ID = Pattern.compile(
            "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$");

    private final UserDirectory directory;
    private final UserRepository users;
    private final JourneyService journeys;
    private final MeterRegistry registry;
    private final Clock clock;
    private final AuditHasher audit;

    public UserAdministration(UserDirectory directory, UserRepository users, JourneyService journeys,
            MeterRegistry registry, Clock clock, AuditHasher audit) {
        this.directory = directory;
        this.users = users;
        this.journeys = journeys;
        this.registry = registry;
        this.clock = clock;
        this.audit = audit;
    }

    public Page<UserView> list(Identity viewer, String limit, String offset, String query) {
        int effective = MigrationService.parseLimit(limit);
        int skip = MigrationService.parseOffset(offset);
        String filter = query(query);
        boolean byEmail = directory.canReveal(viewer);
        List<AppUser> rows = users.list(effective, skip, filter, byEmail);
        return new Page<>(views(rows, viewer), users.count(filter, byEmail));
    }

    public UserView changeRole(Identity actor, String id, String role) {
        AppUser target = id != null && id.contains("@") ? findByEmail(id) : find(id);
        AppUser updated = directory.changeRole(actor.user(), target.email(), role);
        return views(List.of(updated), actor).get(0);
    }

    public RevealedEmail reveal(Identity actor, String id) {
        if (!directory.canReveal(actor)) {
            throw new ForbiddenException(REVEAL_FORBIDDEN,
                    "Solo un admin fijado en ADMIN_EMAILS puede ver el correo completo");
        }
        AppUser target = find(id);
        Instant now = clock.instant().truncatedTo(ChronoUnit.MILLIS);
        users.recordReveal(UserDirectory.normalize(actor.user()), target.publicId(), now);
        registry.counter(REVEALED_METRIC).increment();
        LOG.infof("audit email_revealed actor=%s user=%s", audit.subject(actor.user()), audit.subject(target.email()));
        return new RevealedEmail(target.publicId(), target.email());
    }

    private AppUser find(String id) {
        String publicId = id == null ? "" : id.strip().toLowerCase(Locale.ROOT);
        if (!PUBLIC_ID.matcher(publicId).matches()) {
            throw new NotFoundException("No existe el usuario");
        }
        return users.findByPublicId(publicId).orElseThrow(() -> new NotFoundException("No existe el usuario"));
    }

    private AppUser findByEmail(String email) {
        return users.find(UserDirectory.normalize(email))
                .orElseThrow(() -> new NotFoundException("No existe el usuario"));
    }

    private List<UserView> views(List<AppUser> rows, Identity viewer) {
        List<String> emails = rows.stream().map(AppUser::email).toList();
        Map<String, UserActivity> activity = users.activity(emails);
        Map<String, JourneyState> tours = journeys.tours(emails);
        return rows.stream().map(user -> UserView.of(user, directory.pinned(user.email()),
                user.email().equals(viewer.user()), activity.getOrDefault(user.email(), UserActivity.NONE),
                tours.get(user.email()))).toList();
    }

    static String query(String query) {
        if (query == null || query.isBlank()) {
            return null;
        }
        String value = query.strip().toLowerCase(Locale.ROOT);
        if (value.length() > MAX_QUERY) {
            throw new InvalidRequestException("q: maximo " + MAX_QUERY + " caracteres");
        }
        return value;
    }
}
