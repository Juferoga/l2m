package pro.juferoga.migrador.model;

public record ProjectUpload(String sourceLanguage, String targetLanguage, String projectName, String fileName,
        byte[] archive, String sampleId, String retain, String display) {

    public ProjectUpload(String sourceLanguage, String targetLanguage, String projectName, String fileName,
            byte[] archive, String sampleId, String retain) {
        this(sourceLanguage, targetLanguage, projectName, fileName, archive, sampleId, retain, null);
    }

    public ProjectUpload(String sourceLanguage, String targetLanguage, String projectName, String fileName,
            byte[] archive, String sampleId) {
        this(sourceLanguage, targetLanguage, projectName, fileName, archive, sampleId, null);
    }

    public ProjectUpload(String sourceLanguage, String targetLanguage, String projectName, String fileName,
            byte[] archive) {
        this(sourceLanguage, targetLanguage, projectName, fileName, archive, null);
    }

    public boolean kept() {
        return retain == null || !"false".equals(retain.strip());
    }
}
