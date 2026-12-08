package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import java.util.List;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.UploadRejectedException;
import pro.juferoga.migrador.model.ProjectFile;

class ProjectFilesJsonTest {

    @Test
    void writesCompactSortedArrayWithFixedKeyOrder() {
        List<ProjectFile> files = List.of(
                ProjectFile.ignored("README.txt"),
                ProjectFile.accepted("copy/SOCIO.cpy", "01 SOCIO.\n   05 NOMBRE PIC X(20) VALUE \"Año\".\t\\"),
                ProjectFile.accepted("COOPMAIN.cbl", "STOP RUN."));
        assertEquals("[{\"path\":\"COOPMAIN.cbl\",\"content\":\"STOP RUN.\"},"
                + "{\"path\":\"README.txt\",\"ignored\":true},"
                + "{\"path\":\"copy/SOCIO.cpy\",\"content\":\"01 SOCIO.\\n   05 NOMBRE PIC X(20) VALUE \\\"Año\\\".\\t\\\\\"}]",
                ProjectFilesJson.write(files));
    }

    @Test
    void readsBackWhatItWrites() {
        List<ProjectFile> files = List.of(
                ProjectFile.accepted("COOPMAIN.cbl", "STOP RUN.\n"),
                ProjectFile.ignored("README.txt"),
                ProjectFile.accepted("copy/SOCIO.cpy", "01 SOCIO.\n   05 NOMBRE PIC X(20) VALUE \"Año\".\t\\"));
        assertEquals(files, ProjectFilesJson.read(ProjectFilesJson.write(files)));
        assertEquals(List.of(), ProjectFilesJson.read("[]"));
        assertEquals(List.of(ProjectFile.accepted("A.cbl", "a")),
                ProjectFilesJson.read("[{\"path\":\"A.cbl\",\"extra\":{\"x\":[1]},\"content\":\"a\"}]"));
    }

    @Test
    void dataFilesAreIgnoredForTheEngineButKeepTheirContentAndReadBack() throws Exception {
        List<ProjectFile> files = List.of(ProjectFile.accepted("A.cbl", "X"),
                ProjectFile.data("data/mov.csv", "E;1\n"), ProjectFile.ignored("logo.png"));
        String json = ProjectFilesJson.write(files);
        assertEquals("[{\"path\":\"A.cbl\",\"content\":\"X\"},"
                + "{\"path\":\"data/mov.csv\",\"ignored\":true,\"content\":\"E;1\\n\"},"
                + "{\"path\":\"logo.png\",\"ignored\":true}]", json);
        assertEquals(files, ProjectFilesJson.read(new ObjectMapper().readTree(json)));
        assertEquals(List.of(), ProjectFilesJson.read((JsonNode) null));
        assertEquals(List.of(ProjectFile.ignored("B.cbl")),
                ProjectFilesJson.read(new ObjectMapper().readTree("[{\"path\":\"B.cbl\",\"content\":1},{\"x\":1}]")));
        assertTrue(ProjectFilesJson.limit(List.of(ProjectFile.data("d.csv", "y".repeat(100)))) >= 200);
    }

    @Test
    void isDeterministicRegardlessOfInputOrder() {
        List<ProjectFile> one = List.of(ProjectFile.accepted("B.cbl", "b"), ProjectFile.accepted("A.cbl", "a"),
                ProjectFile.ignored("x.txt"));
        List<ProjectFile> two = List.of(ProjectFile.ignored("x.txt"), ProjectFile.accepted("A.cbl", "a"),
                ProjectFile.accepted("B.cbl", "b"));
        assertEquals(ProjectFilesJson.write(one), ProjectFilesJson.write(two));
        assertEquals("[]", ProjectFilesJson.write(List.of()));
    }

    @Test
    void projectCacheKeyHashesPipesAndFilesJsonVerbatim() {
        String filesJson = ProjectFilesJson.write(List.of(ProjectFile.ignored("README.txt"),
                ProjectFile.accepted("A.cbl", "X")));
        assertEquals("[{\"path\":\"A.cbl\",\"content\":\"X\"},{\"path\":\"README.txt\",\"ignored\":true}]", filesJson);
        assertEquals("migrador:result:project:94c6d26c6752e7c1f176bd85c9bf41cc478c826b505b83579b2f750a4cc65642",
                CacheKeys.projectResult("3.0.0", "cobol", "java", "demo", filesJson, "logger"));
        String base = CacheKeys.projectResult("3.0.0", "cobol", "java", "demo", filesJson, "logger");
        assertNotEquals(base, CacheKeys.projectResult("3.0.0", "cobol", "java", "demo2", filesJson, "logger"));
        assertNotEquals(base, CacheKeys.projectResult("3.0.1", "cobol", "java", "demo", filesJson, "logger"));
        assertNotEquals(base, CacheKeys.projectResult("3.0.0", "cobol", "go", "demo", filesJson, "logger"));
    }

    @Test
    void projectKeysFollowContract() {
        assertEquals("migrador:api:project:P20261205-1a2b3c4d:" + Owners.tag("anonymous"),
                CacheKeys.project("P20261205-1a2b3c4d", "anonymous"));
        assertEquals("migrador:samples:projects", CacheKeys.PROJECT_SAMPLES);
    }

    @Test
    void serializedSizeIsBoundedEvenIfControlCharactersSlipThrough() {
        List<ProjectFile> files = List.of(ProjectFile.accepted("A.cbl", "\u0001".repeat(1000)));
        UploadRejectedException error = assertThrows(UploadRejectedException.class,
                () -> ProjectFilesJson.write(files));
        assertEquals("zip_files_json_too_large", error.reason());
        String quotes = ProjectFilesJson.write(List.of(ProjectFile.accepted("A.cbl", "\"\\".repeat(5000))));
        assertTrue(quotes.length() <= ProjectFilesJson.limit(List.of(ProjectFile.accepted("A.cbl",
                "\"\\".repeat(5000)))));
    }

    @Test
    void limitIsTwiceTheRawSizeCappedAt24Mebibytes() {
        List<ProjectFile> small = List.of(ProjectFile.accepted("A.cbl", "x".repeat(100)), ProjectFile.ignored("b.txt"));
        assertEquals(2 + 2 * 32 + 2 * 5 + 2 * 5 + 200, ProjectFilesJson.limit(small));
        List<ProjectFile> big = new java.util.ArrayList<>();
        String content = "x".repeat(65_536);
        for (int i = 0; i < 200; i++) {
            big.add(ProjectFile.accepted("F" + i + ".cbl", content));
        }
        assertEquals(ProjectFilesJson.MAX_CHARS, ProjectFilesJson.limit(big));
    }
}
