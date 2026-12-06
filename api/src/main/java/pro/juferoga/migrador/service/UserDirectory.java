package pro.juferoga.migrador.service;

import io.micrometer.core.instrument.MeterRegistry;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Optional;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.regex.Pattern;
import java.util.stream.Collectors;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.exception.ConflictException;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.model.AppUser;
import pro.juferoga.migrador.model.MailMessage;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.model.UserView;
import pro.juferoga.migrador.repository.UserRepository;

@ApplicationScoped
public class UserDirectory {

    public static final String ROLE_CHANGES_METRIC = "migrador.role.changes";
    public static final String REGISTERED_METRIC = "migrador.users.registered";
    public static final String ADMIN_PINNED = "admin_pinned";
    public static final long MAX_CACHE_TTL = 30;
    public static final int MAX_CACHED = 10_000;
    public static final int MAX_QUERY = 100;

    private static final Logger LOG = Logger.getLogger(UserDirectory.class);
    private static final Pattern EMAIL = Pattern.compile("^[a-z0-9._@+-]{1," + Owners.MAX_LENGTH + "}$");

    private record Entry(AppUser user, Instant expires) {
    }

    private final UserRepository repository;
    private final MeterRegistry registry;
    private final Clock clock;
    private final Role defaultRole;
    private final Set<String> pinned;
    private final Duration ttl;
    private final Duration touchInterval;
    private final AuditHasher audit;
    private final Map<String, Entry> cache = new ConcurrentHashMap<>();

    @Inject
    public UserDirectory(UserRepository repository, MeterRegistry registry, Clock clock, MigradorConfig config,
            AuditHasher audit) {
        this(repository, registry, clock, defaultRole(config.defaultRole()), config.adminEmails().orElse(List.of()),
                config.roleCacheTtl(), config.touchInterval(), audit);
    }

    public UserDirectory(UserRepository repository, MeterRegistry registry, Clock clock, Role defaultRole,
            List<String> adminEmails, long ttlSeconds, long touchSeconds) {
        this(repository, registry, clock, defaultRole, adminEmails, ttlSeconds, touchSeconds, AuditHasher.random());
    }

    public UserDirectory(UserRepository repository, MeterRegistry registry, Clock clock, Role defaultRole,
            List<String> adminEmails, long ttlSeconds, long touchSeconds, AuditHasher audit) {
        this.audit = audit;
        this.repository = repository;
        this.registry = registry;
        this.clock = clock;
        this.defaultRole = defaultRole;
        this.pinned = adminEmails.stream().map(UserDirectory::normalize).filter(email -> !email.isEmpty())
                .collect(Collectors.toUnmodifiableSet());
        this.ttl = Duration.ofSeconds(Math.max(0, Math.min(ttlSeconds, MAX_CACHE_TTL)));
        this.touchInterval = Duration.ofSeconds(Math.max(0, touchSeconds));
    }

    public static Role defaultRole(String text) {
        Role role = Role.parse(text).orElseThrow(() -> new IllegalStateException(
                "MIGRADOR_DEFAULT_ROLE debe ser migrador | auditor"));
        if (role == Role.ADMIN) {
            throw new IllegalStateException("MIGRADOR_DEFAULT_ROLE no puede ser admin; usa ADMIN_EMAILS");
        }
        return role;
    }

    public static String normalize(String email) {
        return email == null ? "" : email.strip().toLowerCase(Locale.ROOT);
    }

    public boolean pinned(String email) {
        return pinned.contains(normalize(email));
    }

    public AppUser resolve(String email, String displayName) {
        Instant now = clock.instant();
        Entry entry = cache.get(email);
        if (entry != null && now.isBefore(entry.expires())) {
            return entry.user();
        }
        AppUser user = register(email, displayName, now.truncatedTo(ChronoUnit.MILLIS));
        if (cache.size() >= MAX_CACHED) {
            cache.clear();
        }
        cache.put(email, new Entry(user, now.plus(ttl)));
        return user;
    }

    private AppUser register(String email, String displayName, Instant now) {
        Optional<AppUser> existing = repository.find(email);
        if (existing.isEmpty()) {
            Role role = pinned(email) ? Role.ADMIN : defaultRole;
            if (repository.register(email, displayName, role, now, registrationMails(email))) {
                registry.counter(REGISTERED_METRIC, "role", role.value()).increment();
                LOG.infof("audit user_registered user=%s role=%s", audit.subject(email), role.value());
            }
            existing = repository.find(email);
        }
        AppUser user = existing.orElseThrow(() -> new NotFoundException("No existe el usuario"));
        if (pinned(email) && user.role() != Role.ADMIN) {
            repository.promote(email, "ADMIN_EMAILS", now);
            registry.counter(ROLE_CHANGES_METRIC, "from", user.role().value(), "to", Role.ADMIN.value()).increment();
            LOG.infof("audit role_changed actor=ADMIN_EMAILS user=%s from=%s to=admin", audit.subject(email),
                    user.role().value());
            user = user.withRole(Role.ADMIN);
        }
        boolean stale = user.lastSeenAt() == null || !now.isBefore(user.lastSeenAt().plus(touchInterval));
        boolean renamed = displayName != null && !displayName.equals(user.displayName());
        if (stale || renamed) {
            repository.touch(email, displayName, now);
            user = new AppUser(user.email(), displayName == null ? user.displayName() : displayName, user.role(),
                    user.createdAt(), now, user.updatedAt(), user.updatedBy());
        }
        return user;
    }

    List<MailMessage> registrationMails(String email) {
        String registered = normalize(email);
        return pinned.stream().filter(admin -> !admin.equals(registered)).sorted()
                .map(admin -> MailMessage.userRegistered(email, admin)).toList();
    }

    public Page<UserView> list(String limit, String offset, String query) {
        int effective = MigrationService.parseLimit(limit);
        int skip = MigrationService.parseOffset(offset);
        String filter = query(query);
        List<UserView> items = repository.list(effective, skip, filter).stream()
                .map(user -> UserView.of(user, pinned(user.email()))).toList();
        return new Page<>(items, repository.count(filter));
    }

    public UserView changeRole(String actor, String target, String roleText) {
        Role role = Role.parse(roleText).orElseThrow(() -> new InvalidRequestException(
                "role: debe ser admin | migrador | auditor"));
        String email = normalize(target);
        if (!EMAIL.matcher(email).matches()) {
            throw new NotFoundException("No existe el usuario");
        }
        AppUser current = repository.find(email).orElseThrow(() -> new NotFoundException("No existe el usuario"));
        if (pinned(email) && role != Role.ADMIN) {
            throw new ConflictException(ADMIN_PINNED, "El usuario esta fijado como admin en ADMIN_EMAILS");
        }
        Instant now = clock.instant().truncatedTo(ChronoUnit.MILLIS);
        Role previous = repository.changeRole(email, role, actor, now);
        cache.remove(email);
        if (previous != role) {
            registry.counter(ROLE_CHANGES_METRIC, "from", previous.value(), "to", role.value()).increment();
            LOG.infof("audit role_changed actor=%s user=%s from=%s to=%s", audit.subject(actor),
                    audit.subject(email), previous.value(), role.value());
        }
        AppUser updated = previous == role ? current.withRole(role)
                : new AppUser(email, current.displayName(), role, current.createdAt(), current.lastSeenAt(), now, actor);
        return UserView.of(updated, pinned(email));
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
