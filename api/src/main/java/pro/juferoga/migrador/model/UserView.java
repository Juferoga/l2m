package pro.juferoga.migrador.model;

import com.fasterxml.jackson.annotation.JsonInclude;
import java.time.Instant;

public record UserView(String id, String email, Role role, String displayName, Instant createdAt, Instant lastSeenAt,
        boolean pinned, boolean self, UserActivity activity,
        @JsonInclude(JsonInclude.Include.ALWAYS) JourneyState tour) {

    public static UserView of(AppUser user, boolean pinned, boolean self, UserActivity activity, JourneyState tour) {
        return new UserView(user.publicId(), EmailMask.mask(user.email()), user.role(), user.displayName(),
                user.createdAt(), user.lastSeenAt(), pinned, self, activity, tour);
    }
}
