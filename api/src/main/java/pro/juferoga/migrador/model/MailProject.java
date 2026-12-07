package pro.juferoga.migrador.model;

public record MailProject(String id, String name, String sourceLanguage, String targetLanguage, String status,
        String owner, String metricsJson) {
}
