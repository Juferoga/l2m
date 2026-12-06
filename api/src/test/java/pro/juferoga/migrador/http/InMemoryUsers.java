package pro.juferoga.migrador.http;

import java.time.Instant;
import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.concurrent.ConcurrentHashMap;
import pro.juferoga.migrador.exception.ConflictException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.model.AppUser;
import pro.juferoga.migrador.model.MailMessage;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.repository.UserRepository;

class InMemoryUsers extends UserRepository {

    private final Map<String, AppUser> rows = new ConcurrentHashMap<>();

    InMemoryUsers() {
        super(null);
    }

    @Override
    public Optional<AppUser> find(String email) {
        return Optional.ofNullable(rows.get(email));
    }

    @Override
    public boolean insert(String email, String displayName, Role role, Instant now) {
        return rows.putIfAbsent(email, new AppUser(email, displayName, role, now, now, now, "registro")) == null;
    }

    @Override
    public boolean register(String email, String displayName, Role role, Instant now, List<MailMessage> mails) {
        return insert(email, displayName, role, now);
    }

    @Override
    public void touch(String email, String displayName, Instant now) {
        rows.computeIfPresent(email, (key, user) -> new AppUser(key,
                displayName == null ? user.displayName() : displayName, user.role(), user.createdAt(), now,
                user.updatedAt(), user.updatedBy()));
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
    public List<AppUser> list(int limit, int offset, String query) {
        return rows.values().stream().filter(user -> query == null || user.email().contains(query))
                .sorted(Comparator.comparing(AppUser::email)).skip(offset).limit(limit).toList();
    }

    @Override
    public long count(String query) {
        return rows.values().stream().filter(user -> query == null || user.email().contains(query)).count();
    }
}
