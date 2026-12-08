package pro.juferoga.migrador.model;

public record JobRequest(String sourceLanguage, String targetLanguage, String fileName, String codeSha256, int lines,
        String display) {

    public JobRequest(String sourceLanguage, String targetLanguage, String fileName, String codeSha256, int lines) {
        this(sourceLanguage, targetLanguage, fileName, codeSha256, lines, DisplayModes.LOGGER);
    }
}
