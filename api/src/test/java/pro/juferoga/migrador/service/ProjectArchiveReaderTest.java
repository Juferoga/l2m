package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static pro.juferoga.migrador.service.ZipFixtures.entries;
import static pro.juferoga.migrador.service.ZipFixtures.text;
import static pro.juferoga.migrador.service.ZipFixtures.zip;

import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.List;
import java.util.Map;
import java.util.Random;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.UploadRejectedException;
import pro.juferoga.migrador.model.ProjectArchive;
import pro.juferoga.migrador.model.ProjectFile;

class ProjectArchiveReaderTest {

    private static final String MAIN = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. COOPMAIN.\n"
            + "       PROCEDURE DIVISION.\n           CALL 'CALCINT'.\n           STOP RUN.\n";
    private static final String CALC = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CALCINT.\n";
    private static final String SECRET = "SECRETO-NEGOCIO-42";

    @Test
    void validCobolProjectIsNormalizedSortedAndStripped() {
        Map<String, byte[]> items = entries();
        items.put("cooperativa-cobol/", new byte[0]);
        items.put("cooperativa-cobol/COOPMAIN.cbl", text(MAIN));
        items.put("cooperativa-cobol/copy/SOCIO.cpy",
                "       01 SOCIO.\n          05 NOMBRE PIC X(20) VALUE 'Año'.\n".getBytes(StandardCharsets.ISO_8859_1));
        items.put("cooperativa-cobol/CALCINT.CBL", withBom(CALC));
        items.put("cooperativa-cobol/README.txt", text("Proyecto de ejemplo ficticio"));
        items.put("cooperativa-cobol/utils.pas", text("unit Utils;"));
        items.put("cooperativa-cobol/.DS_Store", new byte[] {0, 0, 0, 1, 'B', 'u', 'd', '1'});
        items.put("__MACOSX/cooperativa-cobol/._COOPMAIN.cbl", new byte[] {0, 5, 22, 7});
        items.put("cooperativa-cobol/.git/config", text("[core]"));

        ProjectArchive archive = ProjectArchiveReader.read(zip(items), "cobol");

        assertEquals(List.of("CALCINT.CBL", "COOPMAIN.cbl", "README.txt", "copy/SOCIO.cpy", "utils.pas"),
                archive.files().stream().map(ProjectFile::path).toList());
        assertEquals(3, archive.accepted());
        assertEquals(5 + 2 + 2, archive.lines());
        assertEquals(List.of("README.txt", "utils.pas"), archive.ignored());
        ProjectFile socio = file(archive, "copy/SOCIO.cpy");
        assertTrue(socio.content().contains("VALUE 'Año'"), socio.content());
        assertEquals(CALC, file(archive, "CALCINT.CBL").content());
        assertTrue(file(archive, "README.txt").data());
        assertEquals("Proyecto de ejemplo ficticio", file(archive, "README.txt").content());
        assertNull(file(archive, "utils.pas").content());
    }

    @Test
    void textDataFilesAreKeptVerbatimAndTheRestStaysIgnored() {
        Map<String, byte[]> items = entries();
        items.put("inventario/src/INVENTARIO.cob", text(MAIN));
        items.put("inventario/data/movimientos.csv", text("E;A001;10\r\nS;A001;3\n"));
        items.put("inventario/data/maestro.DAT", text("A001Tornillo   0010\n"));
        items.put("inventario/data/conf.json", text("{\"a\":\"ñ\"}"));
        items.put("inventario/data/binario.dat", new byte[] {'A', 0, 1, 2});
        items.put("inventario/data/latin.txt", "Año".getBytes(StandardCharsets.ISO_8859_1));
        items.put("inventario/data/bidi.txt", text("a" + (char) 0x202E + "b"));
        items.put("inventario/data/grande.csv", text("x".repeat(ProjectArchiveReader.MAX_DATA_FILE_BYTES + 1)));
        items.put("inventario/logo.png", new byte[] {(byte) 0x89, 'P', 'N', 'G'});

        ProjectArchive archive = ProjectArchiveReader.read(ZipFixtures.stored(items), "cobol");

        assertEquals(1, archive.accepted());
        assertEquals("E;A001;10\r\nS;A001;3\n", file(archive, "data/movimientos.csv").content());
        assertTrue(file(archive, "data/movimientos.csv").data());
        assertEquals("A001Tornillo   0010\n", file(archive, "data/maestro.DAT").content());
        assertEquals("{\"a\":\"ñ\"}", file(archive, "data/conf.json").content());
        for (String ignored : List.of("data/binario.dat", "data/latin.txt", "data/bidi.txt", "data/grande.csv",
                "logo.png")) {
            assertNull(file(archive, ignored).content(), ignored);
            assertFalse(file(archive, ignored).data(), ignored);
        }
        assertTrue(archive.ignored().contains("data/movimientos.csv"));
    }

    @Test
    void dataFilesStopBeingKeptOnceTheTotalBudgetIsSpent() {
        Map<String, byte[]> items = entries();
        items.put("MAIN.cbl", text(MAIN));
        String chunk = "y".repeat(ProjectArchiveReader.MAX_DATA_FILE_BYTES);
        int fit = (int) (ProjectArchiveReader.MAX_DATA_BYTES / ProjectArchiveReader.MAX_DATA_FILE_BYTES);
        for (int i = 0; i <= fit; i++) {
            items.put("d" + i + ".txt", text(chunk));
        }
        ProjectArchive archive = ProjectArchiveReader.read(ZipFixtures.stored(items), "cobol");
        long kept = archive.files().stream().filter(ProjectFile::data).count();
        assertEquals(fit, kept);
        assertNull(file(archive, "d" + fit + ".txt").content());
    }

    @Test
    void delphiProjectAcceptsDelphiExtensionsOnly() {
        Map<String, byte[]> items = entries();
        items.put("App.dpr", text("program App;\nuses Calc;\nbegin\nend."));
        items.put("src/Calc.PAS", text("unit Calc;\ninterface\nimplementation\nend."));
        items.put("src/defs.inc", text("{$DEFINE DEMO}"));
        items.put("legacy/MAIN.cbl", text(MAIN));
        ProjectArchive archive = ProjectArchiveReader.read(zip(items), "delphi");
        assertEquals(3, archive.accepted());
        assertEquals(List.of("legacy/MAIN.cbl"), archive.ignored());
    }

    @Test
    void rootIsKeptWhenAcceptedFilesDoNotShareIt() {
        Map<String, byte[]> items = entries();
        items.put("a/A.cbl", text(CALC));
        items.put("b/B.cbl", text(CALC));
        ProjectArchive archive = ProjectArchiveReader.read(zip(items), "cobol");
        assertEquals(List.of("a/A.cbl", "b/B.cbl"), archive.files().stream().map(ProjectFile::path).toList());
    }

    @Test
    void ratioBombIsRejectedWhileInflating() {
        Map<String, byte[]> items = entries();
        items.put("MAIN.cbl", text(CALC));
        items.put("bomb.bin", new byte[5 * 1024 * 1024]);
        byte[] bomb = zip(items);
        assertTrue(bomb.length < 64 * 1024, "el zip bomba debe ser chico: " + bomb.length);
        assertRejected(bomb, "zip_ratio", 400);
    }

    @Test
    void ratioAppliesToSourceFilesToo() {
        Map<String, byte[]> items = entries();
        items.put("SPACES.cbl", text(" ".repeat(60_000)));
        assertRejected(zip(items), "zip_ratio", 400);
    }

    @Test
    void totalUncompressedSizeIsCapped() {
        Random random = new Random(7);
        Map<String, byte[]> items = entries();
        items.put("MAIN.cbl", text(CALC));
        for (int i = 0; i < 21; i++) {
            byte[] data = new byte[1024 * 1024];
            for (int j = 0; j < data.length; j++) {
                data[j] = (byte) (random.nextBoolean() ? 'A' : 'B');
            }
            items.put(String.format("datos/parte%02d.dat", i), data);
        }
        byte[] archive = zip(items);
        assertTrue(archive.length <= ProjectArchiveReader.MAX_ARCHIVE_BYTES, "zip de " + archive.length);
        assertRejected(archive, "zip_uncompressed_too_large", 400);
    }

    @Test
    void pathTraversalIsRejected() {
        assertRejected(single("../evil.cbl"), "zip_path", 400);
        assertRejected(single("src/../../evil.cbl"), "zip_path", 400);
    }

    @Test
    void absolutePathIsRejected() {
        assertRejected(single("/etc/x.cbl"), "zip_path", 400);
    }

    @Test
    void backslashAndDriveLettersAreRejected() {
        assertRejected(single("src\\MAIN.cbl"), "zip_path", 400);
        assertRejected(single("C:/temp/MAIN.cbl"), "zip_path", 400);
        assertRejected(single("src//MAIN.cbl"), "zip_path", 400);
        assertRejected(single("./MAIN.cbl"), "zip_path", 400);
    }

    @Test
    void tooManyEntriesIsRejectedBeforeReadingThem() {
        Map<String, byte[]> items = entries();
        for (int i = 0; i < 201; i++) {
            items.put("P" + i + ".cbl", text(CALC));
        }
        assertRejected(zip(items), "zip_too_many_entries", 400);
        items.remove("P200.cbl");
        assertEquals(200, ProjectArchiveReader.read(zip(items), "cobol").accepted());
    }

    @Test
    void symlinkEntryIsRejected() {
        Map<String, byte[]> items = entries();
        items.put("MAIN.cbl", text(CALC));
        items.put("link.cbl", text("/etc/passwd"));
        byte[] archive = ZipFixtures.withExternalAttributes(zip(items), 1, 0120777L << 16);
        assertRejected(archive, "zip_symlink", 400);
    }

    @Test
    void regularUnixPermissionsAreAccepted() {
        byte[] archive = ZipFixtures.withExternalAttributes(single("MAIN.cbl"), 0, 0100644L << 16);
        assertEquals(1, ProjectArchiveReader.read(archive, "cobol").accepted());
    }

    @Test
    void encryptedEntryIsRejected() {
        Map<String, byte[]> items = entries();
        items.put("MAIN.cbl", text(CALC));
        items.put("CLAVE.cbl", text(CALC));
        assertRejected(ZipFixtures.withEncryptedFlag(zip(items), 1), "zip_encrypted", 400);
    }

    @Test
    void depthOverEightIsRejected() {
        assertEquals(1, ProjectArchiveReader.read(single("a/b/c/d/e/f/g/MAIN.cbl"), "cobol").accepted());
        assertRejected(single("a/b/c/d/e/f/g/h/MAIN.cbl"), "zip_depth", 400);
    }

    @Test
    void oversizeSourceFileIsRejected() {
        Map<String, byte[]> items = entries();
        items.put("BIG.cbl", text("x".repeat(64 * 1024 + 1)));
        assertRejected(ZipFixtures.stored(items), "zip_file_too_large", 400);
    }

    @Test
    void latinOneExpansionBeyondLimitIsRejected() {
        byte[] latin = new byte[40_000];
        Arrays.fill(latin, (byte) 0xF1);
        Map<String, byte[]> items = entries();
        items.put("ENE.cbl", latin);
        assertRejected(ZipFixtures.stored(items), "zip_file_too_large", 400);
    }

    @Test
    void tooManyLinesIsRejected() {
        Map<String, byte[]> items = entries();
        items.put("LONG.cbl", text("D\n".repeat(5001)));
        assertRejected(ZipFixtures.stored(items), "zip_file_too_many_lines", 400);
        items.put("LONG.cbl", text("D\n".repeat(3000)));
        assertEquals(3000, ProjectArchiveReader.read(ZipFixtures.stored(items), "cobol").lines());
    }

    @Test
    void nonZipBytesAreInvalid() {
        assertRejected(text("esto no es un zip " + SECRET), "zip_invalid", 400);
        assertRejected(new byte[0], "zip_invalid", 400);
        byte[] truncated = Arrays.copyOf(single("MAIN.cbl"), 40);
        assertRejected(truncated, "zip_invalid", 400);
    }

    @Test
    void corruptedDataFailsCrc() {
        Map<String, byte[]> items = entries();
        items.put("MAIN.cbl", text(MAIN));
        byte[] archive = ZipFixtures.stored(items);
        int data = ZipFixtures.localHeader(archive, 0) + 30 + "MAIN.cbl".length() + 3;
        archive[data] ^= 0x20;
        assertRejected(archive, "zip_invalid", 400);
    }

    @Test
    void emptyZipOrNoSourceFilesIsRejected() {
        assertRejected(zip(entries()), "zip_empty", 400);
        Map<String, byte[]> items = entries();
        items.put("README.txt", text("nada"));
        items.put(".hidden.cbl", text(CALC));
        items.put("docs/", new byte[0]);
        assertRejected(zip(items), "zip_empty", 400);
    }

    @Test
    void duplicateEntriesAreRejected() {
        Map<String, byte[]> items = entries();
        items.put("MAIN.cbl", text(CALC));
        items.put("main.cbl", text(CALC));
        assertRejected(zip(items), "zip_duplicate", 400);

        Map<String, byte[]> other = entries();
        other.put("AAAA.cbl", text(CALC));
        other.put("BBBB.cbl", text(MAIN));
        assertRejected(ZipFixtures.withRenamedEntry(zip(other), 1, "AAAA.cbl"), "zip_duplicate", 400);
    }

    @Test
    void archiveOverFiveMebibytesIs413() {
        UploadRejectedException error = assertThrows(UploadRejectedException.class,
                () -> ProjectArchiveReader.read(new byte[ProjectArchiveReader.MAX_ARCHIVE_BYTES + 1], "cobol"));
        assertEquals(413, error.status());
        assertEquals("zip_too_large", error.reason());
    }

    @Test
    void errorsNeverEchoFileContents() {
        Map<String, byte[]> items = entries();
        items.put("LONG.cbl", text("      * " + SECRET + "\n" + "D\n".repeat(5001)));
        UploadRejectedException error = assertThrows(UploadRejectedException.class,
                () -> ProjectArchiveReader.read(ZipFixtures.stored(items), "cobol"));
        assertFalse(error.getMessage().contains(SECRET));
        error.details().forEach(detail -> assertFalse(detail.contains(SECRET), detail));
        assertTrue(error.details().get(0).contains("LONG.cbl"), error.details().toString());
    }

    @Test
    void decodeStripsBomAndFallsBackToLatinOne() {
        assertEquals("ok", ProjectArchiveReader.decode(withBom("ok")));
        assertEquals("ñ", ProjectArchiveReader.decode(new byte[] {(byte) 0xF1}));
        assertEquals("ñ", ProjectArchiveReader.decode(text("ñ")));
    }

    @Test
    void outputPathRulesAllowHiddenFilesButNotTraversal() {
        assertNull(ProjectArchiveReader.pathProblem(".gitignore", true));
        assertNull(ProjectArchiveReader.pathProblem("src/main/java/app/migrated/Coopmain.java", true));
        assertTrue(ProjectArchiveReader.pathProblem("../x", true) != null);
        assertTrue(ProjectArchiveReader.pathProblem("dir/", true) != null);
    }

    private static void assertRejected(byte[] archive, String reason, int status) {
        UploadRejectedException error = assertThrows(UploadRejectedException.class,
                () -> ProjectArchiveReader.read(archive, "cobol"));
        assertEquals(reason, error.reason(), error.details().toString());
        assertEquals(status, error.status());
        assertFalse(error.details().isEmpty());
    }

    private static byte[] single(String name) {
        Map<String, byte[]> items = entries();
        items.put(name, text(CALC));
        return zip(items);
    }

    private static ProjectFile file(ProjectArchive archive, String path) {
        return archive.files().stream().filter(file -> file.path().equals(path)).findFirst().orElseThrow();
    }

    private static byte[] withBom(String value) {
        byte[] body = text(value);
        byte[] result = new byte[body.length + 3];
        result[0] = (byte) 0xEF;
        result[1] = (byte) 0xBB;
        result[2] = (byte) 0xBF;
        System.arraycopy(body, 0, result, 3, body.length);
        return result;
    }
}
