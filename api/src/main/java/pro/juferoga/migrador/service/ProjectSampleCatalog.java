package pro.juferoga.migrador.service;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ArrayNode;
import com.fasterxml.jackson.databind.node.MissingNode;
import com.fasterxml.jackson.databind.node.ObjectNode;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.regex.Pattern;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;
import pro.juferoga.migrador.model.ProjectDownload;

@ApplicationScoped
public class ProjectSampleCatalog {

    static final String META_RESOURCE = "samples/project-meta.json";
    static final int MAX_ZIP_BYTES = 1024 * 1024;
    static final String README = "README.txt";
    static final List<String> META_FIELDS = List.of("nivel", "cobertura", "estado", "motor", "fecha", "github");
    static final List<String> SIZE_FIELDS = List.of("archivos", "lineas");

    private static final Pattern ID = Pattern.compile("^[A-Za-z0-9._-]{1,64}$");
    private static final Map<String, String> LANGUAGES = Map.of("cobol", "COBOL", "delphi", "Delphi");
    private static final Map<String, String> EXTENSIONS = Map.of("cobol", ".cbl .cob .cpy .cobol", "delphi",
            ".pas .dpr .inc");

    private record Enriched(String raw, String json) {
    }

    private final CatalogService catalog;
    private final ObjectMapper mapper;
    private final JsonNode meta;
    private volatile Enriched last = new Enriched(null, null);

    @Inject
    public ProjectSampleCatalog(CatalogService catalog, ObjectMapper mapper) {
        this(catalog, mapper, loadMeta(mapper));
    }

    ProjectSampleCatalog(CatalogService catalog, ObjectMapper mapper, JsonNode meta) {
        this.catalog = catalog;
        this.mapper = mapper;
        this.meta = meta;
    }

    public String list() {
        String raw = catalog.projectSamples();
        Enriched current = last;
        if (raw.equals(current.raw())) {
            return current.json();
        }
        String json = enrich(raw, meta, mapper);
        last = new Enriched(raw, json);
        return json;
    }

    public Optional<ProjectDownload> houseZip(String id) {
        if (id == null || !ID.matcher(id).matches()) {
            return Optional.empty();
        }
        return find(catalog.projectSamples(), id, mapper)
                .filter(ProjectSampleCatalog::downloadable)
                .flatMap(sample -> zip(sample, id))
                .map(zip -> new ProjectDownload(id + ".zip", zip));
    }

    static String enrich(String raw, JsonNode meta, ObjectMapper mapper) {
        JsonNode root;
        try {
            root = mapper.readTree(raw);
        } catch (IOException exception) {
            return raw;
        }
        if (root == null || !root.isArray()) {
            return raw;
        }
        JsonNode samples = meta.path("ejemplos");
        for (JsonNode node : root) {
            if (node instanceof ObjectNode sample) {
                decorate(sample, samples.path(sample.path("id").asText("")));
            }
        }
        try {
            return mapper.writeValueAsString(root);
        } catch (IOException exception) {
            return raw;
        }
    }

    private static void decorate(ObjectNode sample, JsonNode extra) {
        sample.put("descargable", downloadable(sample));
        if (!extra.isObject()) {
            return;
        }
        for (String field : META_FIELDS) {
            if (extra.has(field)) {
                sample.set(field, extra.get(field));
            }
        }
        for (String field : SIZE_FIELDS) {
            if (!sample.has(field) && extra.has(field)) {
                sample.set(field, extra.get(field));
            }
        }
    }

    static boolean downloadable(JsonNode sample) {
        JsonNode origin = sample.path("origen");
        return (origin.isMissingNode() || origin.isNull()) && sample.path("files").isArray();
    }

    static Optional<JsonNode> find(String raw, String id, ObjectMapper mapper) {
        try {
            JsonNode root = mapper.readTree(raw);
            if (root instanceof ArrayNode samples) {
                for (JsonNode sample : samples) {
                    if (id.equals(sample.path("id").asText(null))) {
                        return Optional.of(sample);
                    }
                }
            }
        } catch (IOException exception) {
            return Optional.empty();
        }
        return Optional.empty();
    }

    static Optional<byte[]> zip(JsonNode sample, String id) {
        List<Map.Entry<String, byte[]>> entries = new ArrayList<>();
        entries.add(Map.entry(README, readme(sample, id).getBytes(StandardCharsets.UTF_8)));
        long total = entries.getFirst().getValue().length;
        for (JsonNode file : sample.path("files")) {
            String path = file.path("path").asText("");
            byte[] content = file.path("content").asText("").getBytes(StandardCharsets.UTF_8);
            total += content.length;
            if (path.isEmpty() || path.equalsIgnoreCase(README) || total > MAX_ZIP_BYTES) {
                return Optional.empty();
            }
            entries.add(Map.entry(path, content));
        }
        ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        try (ZipOutputStream zip = new ZipOutputStream(buffer, StandardCharsets.UTF_8)) {
            for (Map.Entry<String, byte[]> entry : entries) {
                zip.putNextEntry(new ZipEntry(entry.getKey()));
                zip.write(entry.getValue());
                zip.closeEntry();
            }
        } catch (IOException | IllegalArgumentException exception) {
            return Optional.empty();
        }
        return buffer.size() > MAX_ZIP_BYTES ? Optional.empty() : Optional.of(buffer.toByteArray());
    }

    static String readme(JsonNode sample, String id) {
        String source = sample.path("sourceLanguage").asText("");
        String language = LANGUAGES.getOrDefault(source, source);
        return sample.path("title").asText(id) + "\n\n"
                + "Proyecto de ejemplo de Legacy2Modern (" + id + "), en " + language + ".\n"
                + "Es código ficticio escrito para el migrador; no viene de terceros.\n\n"
                + "Cómo usarlo\n"
                + "1. Abre Migrar proyecto en Legacy2Modern.\n"
                + "2. Elige " + language + " como origen y el destino que quieras.\n"
                + "3. Arrastra este .zip a la zona de carga. Puedes cambiar o agregar archivos antes de subirlo.\n\n"
                + "Límites del .zip: 5 MiB, 200 entradas, 64 KiB y 5000 líneas por archivo.\n"
                + "Solo se migran los archivos " + EXTENSIONS.getOrDefault(source, "fuente")
                + "; este README.txt se ignora.\n";
    }

    static JsonNode loadMeta(ObjectMapper mapper) {
        try (InputStream input = resource()) {
            return input == null ? MissingNode.getInstance() : mapper.readTree(input);
        } catch (IOException exception) {
            return MissingNode.getInstance();
        }
    }

    private static InputStream resource() {
        InputStream input = Thread.currentThread().getContextClassLoader().getResourceAsStream(META_RESOURCE);
        return input != null ? input : ProjectSampleCatalog.class.getClassLoader().getResourceAsStream(META_RESOURCE);
    }
}
