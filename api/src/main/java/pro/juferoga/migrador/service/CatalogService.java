package pro.juferoga.migrador.service;

import jakarta.enterprise.context.ApplicationScoped;

@ApplicationScoped
public class CatalogService {

    static final String EMPTY_CATALOG = "{\"engineVersion\":null,\"rules\":[],\"warnings\":[]}";
    static final String EMPTY_SAMPLES = "[]";

    private final CacheService cache;

    public CatalogService(CacheService cache) {
        this.cache = cache;
    }

    public String rules() {
        return cache.get("catalog", CacheKeys.CATALOG).orElse(EMPTY_CATALOG);
    }

    public String samples() {
        return cache.get("samples", CacheKeys.SAMPLES).orElse(EMPTY_SAMPLES);
    }

    public String projectSamples() {
        return cache.get("samples", CacheKeys.PROJECT_SAMPLES).orElse(EMPTY_SAMPLES);
    }
}
