package pro.juferoga.migrador.model;

public record ProjectRequest(String sourceLanguage, String targetLanguage, String projectName, int files, int lines) {
}
