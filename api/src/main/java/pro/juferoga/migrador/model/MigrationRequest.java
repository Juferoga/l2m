package pro.juferoga.migrador.model;

public record MigrationRequest(String sourceLanguage, String targetLanguage, String code, String fileName) {
}
