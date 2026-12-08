package pro.juferoga.migrador.http;

import java.time.Instant;
import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.CopyOnWriteArrayList;
import pro.juferoga.migrador.exception.ConflictException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.model.AppUser;
import pro.juferoga.migrador.model.MailMessage;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.model.UserActivity;
import pro.juferoga.migrador.repository.UserRepository;

class InMemoryUsers extends UserRepository {

    private final Map<String, AppUser> rows = new ConcurrentHashMap<>();
    private final List<String> reveals = new CopyOnWriteArrayList<>();

    InMemoryUsers() {
        super(null);
    }

    @Override
    public Optional<AppUser> find(String email) {
        return Optional.ofNullable(rows.get(email));
    }

    @Override
    public boolean insert(String email, String displayName, Role role, Instant now) {
        return rows.putIfAbsent(email, new AppUser(email, displayName, role, now, now, now, "registro",
                UUID.randomUUID().toString())) == null;
    }

    @Override
    public boolean register(String email, String displayName, Role role, Instant now, List<MailMessage> mails) {
        return insert(email, displayName, role, now);
    }

    @Override
    public void touch(String email, String displayName, Instant now) {
        rows.computeIfPresent(email, (key, user) -> new AppUser(key,
                displayName == null ? user.displayName() : displayName, user.role(), user.createdAt(), now,
                user.updatedAt(), user.updatedBy(), user.publicId()));
    }

    @Override
    public void promote(String email, String by, Instant now) {
        rows.computeIfPresent(email, (key, user) -> user.withRole(Role.ADMIN));
    }

    @Override
    public synchronized Role changeRole(String email, Role role, String by, Instant now) {
        AppUser user = rows.get(email);
        if (user == null) {
            throw new NotFoundException("No existe el usuario");
        }
        long admins = rows.values().stream().filter(row -> row.role() == Role.ADMIN).count();
        if (user.role() == Role.ADMIN && role != Role.ADMIN && admins <= 1) {
            throw new ConflictException(LAST_ADMIN, "No se puede quitar el rol al ultimo admin");
        }
        rows.put(email, user.withRole(role));
        return user.role();
    }

    @Override
    public Optional<AppUser> findByPublicId(String publicId) {
        return rows.values().stream().filter(user -> publicId.equals(user.publicId())).findFirst();
    }

    @Override
    public List<AppUser> list(int limit, int offset, String query, boolean byEmail) {
        return rows.values().stream().filter(user -> matches(user, query, byEmail))
                .sorted(Comparator.comparing(AppUser::email)).skip(offset).limit(limit).toList();
    }

    @Override
    public long count(String query, boolean byEmail) {
        return rows.values().stream().filter(user -> matches(user, query, byEmail)).count();
    }

    @Override
    public Map<String, UserActivity> activity(List<String> emails) {
        return Map.of();
    }

    @Override
    public void recordReveal(String actor, String publicId, Instant now) {
        reveals.add(actor + ">" + publicId);
    }

    List<String> reveals() {
        return List.copyOf(reveals);
    }

    private static boolean matches(AppUser user, String query, boolean byEmail) {
        if (query == null) {
            return true;
        }
        boolean byName = user.displayName() != null && user.displayName().toLowerCase().contains(query);
        return byName || byEmail && user.email().contains(query);
    }
}
