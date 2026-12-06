package pro.juferoga.migrador.model;

import pro.juferoga.migrador.service.Hashing;

public record MailMessage(String eventKey, String kind, String refId, String recipient) {

    public static final String USER_REGISTERED = "user_registered";
    public static final String PROJECT_RESULT = "project_result";
    public static final String PROJECT_KEY_PREFIX = "project:";

    public static MailMessage userRegistered(String email, String admin) {
        return new MailMessage("user:" + Hashing.sha256Hex(email).substring(0, 32) + ":"
                + Hashing.sha256Hex(admin).substring(0, 16), USER_REGISTERED, email, admin);
    }

    public static MailMessage projectResult(String projectId, String owner) {
        return new MailMessage(PROJECT_KEY_PREFIX + projectId, PROJECT_RESULT, projectId, owner);
    }

    public String eventTag() {
        return Hashing.sha256Hex(eventKey).substring(0, 12);
    }
}
