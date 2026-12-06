package pro.juferoga.migrador.model;

import java.time.Instant;

public record MailUser(String email, String displayName, String role, Instant createdAt) {
}
