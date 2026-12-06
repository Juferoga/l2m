package pro.juferoga.migrador.service;

import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.ObjectMapper;
import jakarta.enterprise.context.ApplicationScoped;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.repository.JobRepository;
import pro.juferoga.migrador.repository.ProjectRepository;

@ApplicationScoped
public class SummaryService {

    private final JobRepository repository;
    private final ProjectRepository projects;
    private final CacheService cache;
    private final ObjectMapper mapper;
    private final MigradorConfig config;

    public SummaryService(JobRepository repository, ProjectRepository projects, CacheService cache,
            ObjectMapper mapper, MigradorConfig config) {
        this.repository = repository;
        this.projects = projects;
        this.cache = cache;
        this.mapper = mapper;
        this.config = config;
    }

    public String summary(String owner) {
        String key = CacheKeys.summary(owner);
        return cache.get("summary", key).orElseGet(() -> {
            int window = config.summaryWindow();
            String body = write(SummaryCalculator.summarize(repository.recentForSummary(window, owner),
                    projects.recentForSummary(window, owner), mapper));
            cache.put(key, body, config.summaryTtl());
            return body;
        });
    }

    private String write(Object value) {
        try {
            return mapper.writeValueAsString(value);
        } catch (JsonProcessingException exception) {
            throw new IllegalStateException(exception);
        }
    }
}
