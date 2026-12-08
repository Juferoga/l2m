package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.when;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.model.ProjectArchive;
import pro.juferoga.migrador.model.ProjectDownload;

class ProjectSampleCatalogTest {

    private static final String CATALOG = """
            [{"id":"cooperativa-cobol","sourceLanguage":"cobol","title":"Cooperativa",
              "files":[{"path":"MAIN.cbl","content":"       IDENTIFICATION DIVISION.\\n       PROGRAM-ID. MAIN.\\n"},
                       {"path":"copy/SOCIO.cpy","content":"       01  SOCIO PIC X.\\n"}]},
             {"id":"ompf-cobol-curso4","sourceLanguage":"cobol","title":"Curso 4",
              "files":[{"path":"A.cbl","content":"x"}],
              "origen":{"repo":"o/r","commit":"abc","url":"https://github.com/o/r/tree/abc","licencia":"CC-BY-4.0","ruta":"."},
              "archivos":2,"lineas":90}]
            """;
    private static final String META = """
            {"version":1,"ejemplos":{
              "cooperativa-cobol":{"nivel":"medio","origen":"casa","archivos":6,"lineas":115,
                "cobertura":{"java":0.473},"estado":"ok","motor":"2.1.0","fecha":"2026-12-04"},
              "ompf-cobol-curso4":{"nivel":"basico","origen":"corpus","archivos":3,"lineas":91,
                "cobertura":{"java":1.0,"go":1.0},"estado":"ok","motor":"3.0.0","fecha":"2026-12-05",
                "licencia":"CC-BY-4.0","github":"https://github.com/o/r/tree/abc"}}}
            """;

    private final ObjectMapper mapper = new ObjectMapper();
    private CatalogService cache;
    private ProjectSampleCatalog catalog;

    @BeforeEach
    void setUp() throws IOException {
        cache = mock(CatalogService.class);
        when(cache.projectSamples()).thenReturn(CATALOG);
        catalog = new ProjectSampleCatalog(cache, mapper, mapper.readTree(META));
    }

    @Test
    void enrichesEachSampleByIdWithoutDroppingWhatTheWorkerSent() throws IOException {
        JsonNode list = mapper.readTree(catalog.list());
        JsonNode own = list.get(0);
        assertEquals("medio", own.path("nivel").asText());
        assertEquals(0.473, own.path("cobertura").path("java").asDouble());
        assertEquals("2.1.0", own.path("motor").asText());
        assertEquals(6, own.path("archivos").asInt());
        assertEquals(115, own.path("lineas").asInt());
        assertTrue(own.path("descargable").asBoolean());
        assertEquals(2, own.path("files").size());
        assertTrue(own.path("files").get(0).has("content"));
        assertFalse(own.has("github"));
        assertFalse(own.has("origen"));

        JsonNode repo = list.get(1);
        assertFalse(repo.path("descargable").asBoolean());
        assertEquals(2, repo.path("archivos").asInt());
        assertEquals(90, repo.path("lineas").asInt());
        assertEquals("https://github.com/o/r/tree/abc", repo.path("github").asText());
        assertEquals("CC-BY-4.0", repo.path("origen").path("licencia").asText());
        assertFalse(repo.has("licencia"));
    }

    @Test
    void reusesTheEnrichedJsonWhileTheCatalogDoesNotChange() {
        String first = catalog.list();
        assertSame(first, catalog.list());
        when(cache.projectSamples()).thenReturn("[]");
        assertEquals("[]", catalog.list());
    }

    @Test
    void samplesWithoutMetadataStillGetDescargable() throws IOException {
        JsonNode list = mapper.readTree(ProjectSampleCatalog.enrich(CATALOG, mapper.readTree("{}"), mapper));
        assertTrue(list.get(0).path("descargable").asBoolean());
        assertFalse(list.get(0).has("nivel"));
        assertEquals("no json", ProjectSampleCatalog.enrich("no json", mapper.readTree(META), mapper));
    }

    @Test
    void houseSamplesDownloadAsAZipWithAReadmeThatTheUploadAccepts() throws IOException {
        ProjectDownload download = catalog.houseZip("cooperativa-cobol").orElseThrow();
        assertEquals("cooperativa-cobol.zip", download.fileName());
        Map<String, String> entries = unzip(download.zip());
        assertEquals(List.of("README.txt", "MAIN.cbl", "copy/SOCIO.cpy"), List.copyOf(entries.keySet()));
        String readme = entries.get("README.txt");
        assertTrue(readme.startsWith("Cooperativa\n"), readme);
        assertTrue(readme.contains("Migrar proyecto"), readme);
        assertTrue(readme.contains("COBOL como origen"), readme);
        assertTrue(readme.contains("200 entradas, 64 KiB y 5000 líneas"), readme);
        ProjectArchive archive = ProjectArchiveReader.read(download.zip(), "cobol");
        assertEquals(2, archive.accepted());
        assertEquals(List.of("README.txt"), archive.ignored());
    }

    @Test
    void corpusUnknownAndMalformedIdsAreNotDownloadable() {
        assertTrue(catalog.houseZip("ompf-cobol-curso4").isEmpty());
        assertTrue(catalog.houseZip("no-existe").isEmpty());
        assertTrue(catalog.houseZip("../etc").isEmpty());
        assertTrue(catalog.houseZip("").isEmpty());
        assertTrue(catalog.houseZip(null).isEmpty());
        when(cache.projectSamples()).thenReturn("roto");
        assertTrue(catalog.houseZip("cooperativa-cobol").isEmpty());
    }

    @Test
    void samplesOverTheCapOrWithAReadmeOfTheirOwnAreNotZipped() throws IOException {
        String big = "x".repeat(ProjectSampleCatalog.MAX_ZIP_BYTES);
        JsonNode heavy = mapper.readTree("{\"id\":\"g\",\"sourceLanguage\":\"cobol\",\"title\":\"G\",\"files\":"
                + "[{\"path\":\"A.cbl\",\"content\":\"" + big + "\"}]}");
        assertTrue(ProjectSampleCatalog.zip(heavy, "g").isEmpty());
        JsonNode clash = mapper.readTree("{\"id\":\"r\",\"files\":[{\"path\":\"readme.txt\",\"content\":\"x\"}]}");
        assertTrue(ProjectSampleCatalog.zip(clash, "r").isEmpty());
        JsonNode twice = mapper.readTree("{\"id\":\"d\",\"files\":[{\"path\":\"A.cbl\",\"content\":\"x\"},"
                + "{\"path\":\"A.cbl\",\"content\":\"y\"}]}");
        assertTrue(ProjectSampleCatalog.zip(twice, "d").isEmpty());
    }

    @Test
    void theVersionedMetadataCoversTheHouseAndCorpusSamples() {
        JsonNode meta = ProjectSampleCatalog.loadMeta(mapper).path("ejemplos");
        for (String id : List.of("cooperativa-cobol", "facturacion-delphi", "cuentas-delphi", "transferencias-cobol",
                "despacho-cobol", "calculo-cobol", "ibm-zopeneditor-sam", "ompf-cobol-curso3", "ompf-cobol-curso4",
                "dmvc-bloom-filter", "dmvc-console-colors", "dmvc-articles-crud", "ibm-cash-account",
                "core-banking-cobol", "cob-inventario", "cisp-lisp", "dmvc-activerecord-crud",
                "dmvc-exception-handling")) {
            JsonNode sample = meta.path(id);
            assertTrue(List.of("basico", "medio", "dificil").contains(sample.path("nivel").asText()), id);
            assertTrue(sample.path("archivos").asInt() > 0, id);
            assertTrue(sample.path("lineas").asInt() > 0, id);
            assertEquals(sample.path("origen").asText().equals("corpus"), sample.has("github"), id);
        }
        assertTrue(meta.path("dmvc-articles-crud").path("github").asText()
                .startsWith("https://github.com/danieleteti/delphimvcframework/tree/"));
    }

    private static Map<String, String> unzip(byte[] zip) throws IOException {
        Map<String, String> entries = new LinkedHashMap<>();
        try (ZipInputStream input = new ZipInputStream(new ByteArrayInputStream(zip), StandardCharsets.UTF_8)) {
            for (ZipEntry entry = input.getNextEntry(); entry != null; entry = input.getNextEntry()) {
                entries.put(entry.getName(), new String(input.readAllBytes(), StandardCharsets.UTF_8));
            }
        }
        return entries;
    }
}
