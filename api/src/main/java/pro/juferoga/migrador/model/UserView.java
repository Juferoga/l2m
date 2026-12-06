package pro.juferoga.migrador.model;

import java.time.Instant;

public record UserView(String email, Role role, String displayName, Instant createdAt, Instant lastSeenAt,
        boolean pinned) {

    public static UserView of(AppUser user, boolean pinned) {
        return new UserView(user.email(), user.role(), user.displayName(), user.createdAt(), user.lastSeenAt(), pinned);
    }
}
