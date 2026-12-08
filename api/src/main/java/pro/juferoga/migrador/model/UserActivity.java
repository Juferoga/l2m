package pro.juferoga.migrador.model;

import com.fasterxml.jackson.annotation.JsonInclude;
import java.time.Instant;

public record UserActivity(long migrations, long projects, long failed,
        @JsonInclude(JsonInclude.Include.ALWAYS) Instant lastActivityAt) {

    public static final UserActivity NONE = new UserActivity(0, 0, 0, null);
}
