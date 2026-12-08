package pro.juferoga.migrador.model;

public record ProjectSource(String id, String sourceLanguage, String targetLanguage, String projectName,
        String archiveSha256, String filesJson, boolean retain, String display) {
}
