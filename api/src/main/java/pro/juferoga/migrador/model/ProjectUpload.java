package pro.juferoga.migrador.model;

public record ProjectUpload(String sourceLanguage, String targetLanguage, String projectName, String fileName,
        byte[] archive, String sampleId) {

    public ProjectUpload(String sourceLanguage, String targetLanguage, String projectName, String fileName,
            byte[] archive) {
        this(sourceLanguage, targetLanguage, projectName, fileName, archive, null);
    }
}
