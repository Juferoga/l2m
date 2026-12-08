package pro.juferoga.migrador.model;

public record SurveyContext(String sourceLanguage, String targetLanguage, String kind, boolean cached,
        String durationBucket, String engineVersion) {
}
