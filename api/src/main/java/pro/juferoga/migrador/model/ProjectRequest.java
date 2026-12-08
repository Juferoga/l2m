package pro.juferoga.migrador.model;

public record ProjectRequest(String sourceLanguage, String targetLanguage, String projectName, int files, int lines,
        String display) {

    public ProjectRequest(String sourceLanguage, String targetLanguage, String projectName, int files, int lines) {
        this(sourceLanguage, targetLanguage, projectName, files, lines, DisplayModes.LOGGER);
    }
}
