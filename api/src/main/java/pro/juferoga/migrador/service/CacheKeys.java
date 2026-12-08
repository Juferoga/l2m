package pro.juferoga.migrador.service;

import java.util.Objects;
import pro.juferoga.migrador.model.DisplayModes;

public final class CacheKeys {

    public static final String CATALOG = "migrador:catalog";
    public static final String SAMPLES = "migrador:samples";
    public static final String PROJECT_SAMPLES = "migrador:samples:projects";
    public static final String ENGINE_VERSION = "migrador:engine:version";
    public static final String SUMMARY = "migrador:api:summary";
    public static final String WORKERS_PREFIX = "migrador:workers:";
    public static final String WORKERS_INDEX = WORKERS_PREFIX + "index";
    public static final String JOB_STREAM = "migrador:jobs";
    public static final String WORKER_GROUP = "workers";
    public static final String ALL_OWNERS = "all";

    private CacheKeys() {
    }

    public static String worker(String id) {
        return WORKERS_PREFIX + id;
    }

    public static String job(String id, String owner) {
        return "migrador:api:job:" + id + ":" + Owners.tag(Objects.requireNonNull(owner, "owner"));
    }

    public static String jobAnyOwner(String id) {
        return "migrador:api:job:" + id + ":" + ALL_OWNERS;
    }

    public static String project(String id, String owner) {
        return "migrador:api:project:" + id + ":" + Owners.tag(Objects.requireNonNull(owner, "owner"));
    }

    public static String projectAnyOwner(String id) {
        return "migrador:api:project:" + id + ":" + ALL_OWNERS;
    }

    public static String summary(String owner) {
        return SUMMARY + ":" + Owners.tag(owner);
    }

    public static String projectResultHash(String engineVersion, String sourceLanguage, String targetLanguage,
            String projectName, String filesJson, String display) {
        return Hashing.sha256Hex(engineVersion + "|" + sourceLanguage + "|" + targetLanguage + "|" + projectName + "|"
                + filesJson + displaySuffix(display));
    }

    public static String projectResult(String engineVersion, String sourceLanguage, String targetLanguage,
            String projectName, String filesJson, String display) {
        return "migrador:result:project:"
                + projectResultHash(engineVersion, sourceLanguage, targetLanguage, projectName, filesJson, display);
    }

    public static String resultHash(String engineVersion, String sourceLanguage, String targetLanguage, String code,
            String display) {
        return Hashing.sha256Hex(engineVersion + "|" + sourceLanguage + "|" + targetLanguage + "|" + code
                + displaySuffix(display));
    }

    public static String result(String engineVersion, String sourceLanguage, String targetLanguage, String code,
            String display) {
        return "migrador:result:" + resultHash(engineVersion, sourceLanguage, targetLanguage, code, display);
    }

    private static String displaySuffix(String display) {
        return DisplayModes.LOGGER.equals(display) ? "" : "|" + display;
    }
}
