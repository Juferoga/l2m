package pro.juferoga.migrador.model;

public record JobRequest(String sourceLanguage, String targetLanguage, String fileName, String codeSha256, int lines) {
}
