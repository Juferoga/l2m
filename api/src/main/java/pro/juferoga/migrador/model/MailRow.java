package pro.juferoga.migrador.model;

public record MailRow(long id, MailMessage message, int attempts) {
}
