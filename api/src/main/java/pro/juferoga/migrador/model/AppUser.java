package pro.juferoga.migrador.model;

import java.time.Instant;

public record AppUser(String email, String displayName, Role role, Instant createdAt, Instant lastSeenAt,
        Instant updatedAt, String updatedBy) {

    public AppUser withRole(Role newRole) {
        return new AppUser(email, displayName, newRole, createdAt, lastSeenAt, updatedAt, updatedBy);
    }
}
