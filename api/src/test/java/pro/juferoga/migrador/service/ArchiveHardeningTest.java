package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static pro.juferoga.migrador.service.ZipFixtures.entries;
import static pro.juferoga.migrador.service.ZipFixtures.text;
import static pro.juferoga.migrador.service.ZipFixtures.zip;

import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Random;
import java.util.zip.CRC32;
import java.util.zip.Deflater;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.ValueSource;
import pro.juferoga.migrador.exception.UploadRejectedException;
import pro.juferoga.migrador.model.ProjectArchive;
import pro.juferoga.migrador.model.ProjectFile;

class ArchiveHardeningTest {

    private static final String CALC = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. CALCINT.\n";

    @Test
    void controlCharactersInSourcesAreRejected() {
        assertRejected(single("MAIN.cbl", "       DISPLAY 'A'.\u0001\u0002\n"), "zip_control_chars");
        assertRejected(single("MAIN.cbl", "       DISPLAY 'A'.\u0000\n"), "zip_control_chars");
        assertRejected(single("MAIN.cbl", "\u001B[31m       DISPLAY 'A'.\n"), "zip_control_chars");
    }

    @Test
    void tabCarriageReturnFormFeedAndTrailingEofAreAccepted() {
        ProjectArchive archive = ProjectArchiveReader.read(
                single("MAIN.cbl", "\t" + CALC.replace("\n", "\r\n") + "\f\n\u001A\u001A"), "cobol");
        ProjectFile file = archive.files().get(0);
        assertFalse(file.content().contains("\u001A"));
        assertTrue(file.content().contains("\f"));
    }

    @Test
    void bidiOverridesAreRejected() {
        assertRejected(single("MAIN.cbl", "      * comentario \u202E sorpresa\n" + CALC), "zip_bidi");
        assertRejected(single("MAIN.cbl", CALC + "      * \u2066oculto\u2069\n"), "zip_bidi");
    }

    @ParameterizedTest
    @ValueSource(strings = {"CON.cbl", "con.cbl", "AUX", "nul.cpy", "Prn.txt", "COM1.cbl", "lpt9.cob",
            "src/CON/MAIN.cbl", "MAIN.cbl.", "MAIN.cbl ", "src./MAIN.cbl", "src /MAIN.cbl"})
    void windowsUnsafeNamesAreRejected(String name) {
        assertTrue(ProjectArchiveReader.pathProblem(name, false) != null, name);
        Map<String, byte[]> items = entries();
        items.put("OK.cbl", text(CALC));
        items.put(name, text(CALC));
        assertRejected(zip(items), "zip_path");
    }

    @ParameterizedTest
    @ValueSource(strings = {"MAIN\u202Elbc.cbl", "a\u2066b.cbl", "x\u200E.cbl", "x\u200F.cbl", "c\u0085.cbl",
            "c\u009B.cbl", "dir\u2069/MAIN.cbl"})
    void bidiAndC1CharactersInNamesAreRejected(String name) {
        assertTrue(ProjectArchiveReader.pathProblem(name, false) != null, name);
        Map<String, byte[]> items = entries();
        items.put(name, text(CALC));
        UploadRejectedException error = assertThrows(UploadRejectedException.class,
                () -> ProjectArchiveReader.read(zip(items), "cobol"));
        assertEquals("zip_path", error.reason());
        assertTrue(error.details().get(0).chars().noneMatch(c -> (c >= 0x80 && c <= 0x9f) || c == 0x202E
                || c == 0x2066 || c == 0x200E || c == 0x200F || c == 0x2069));
    }

    @ParameterizedTest
    @ValueSource(strings = {"CONSOLA.cbl", "COM10.cbl", "LPT0.cbl", "auxiliar/MAIN.cbl", "PRNT.cpy", "NULO.cbl"})
    void lookalikesOfReservedNamesAreAccepted(String name) {
        assertNull(ProjectArchiveReader.pathProblem(name, false), name);
    }

    @Test
    void namesCollidingAfterNfcAndCaseFoldingAreDuplicates() {
        Map<String, byte[]> items = entries();
        items.put("CAFÉ.cbl", text(CALC));
        items.put("café.cbl", text(CALC));
        assertRejected(zip(items), "zip_duplicate");
    }

    @Test
    void ratioUsesBytesActuallyConsumedNotTheDeclaredSize() {
        byte[] zeros = new byte[1024 * 1024];
        byte[] stream = deflate(zeros);
        byte[] noise = new byte[20_000];
        new Random(3).nextBytes(noise);
        byte[] padded = new byte[stream.length + noise.length];
        System.arraycopy(stream, 0, padded, 0, stream.length);
        System.arraycopy(noise, 0, padded, stream.length, noise.length);
        byte[] archive = rawZip(List.of(
                new Raw("MAIN.cbl", deflate(text(CALC)), text(CALC)),
                new Raw("datos.bin", padded, zeros)));
        assertTrue(zeros.length < (long) padded.length * ProjectArchiveReader.MAX_RATIO,
                "con el tamano declarado la razon parece aceptable");
        assertRejected(archive, "zip_ratio");
    }

    @Test
    void bytesLeftAfterTheCompressedStreamAreRejected() {
        byte[] data = text(CALC);
        byte[] stream = deflate(data);
        byte[] padded = new byte[stream.length + 16];
        System.arraycopy(stream, 0, padded, 0, stream.length);
        assertRejected(rawZip(List.of(new Raw("MAIN.cbl", padded, data))), "zip_invalid");
        assertEquals(1, ProjectArchiveReader.read(rawZip(List.of(new Raw("MAIN.cbl", stream, data))), "cobol")
                .accepted());
    }

    @Test
    void totalSourceBytesAreCapped() {
        Random random = new Random(11);
        Map<String, byte[]> items = entries();
        StringBuilder line = new StringBuilder();
        for (int i = 0; i < 135; i++) {
            StringBuilder content = new StringBuilder();
            while (content.length() < 63_900) {
                line.setLength(0);
                for (int j = 0; j < 79; j++) {
                    line.append(random.nextBoolean() ? 'A' : 'B');
                }
                content.append(line).append('\n');
            }
            items.put(String.format("P%03d.cbl", i), text(content.toString()));
        }
        byte[] archive = zip(items);
        assertTrue(archive.length <= ProjectArchiveReader.MAX_ARCHIVE_BYTES, "zip de " + archive.length);
        assertRejected(archive, "zip_sources_too_large");
    }

    private record Raw(String name, byte[] stored, byte[] plain) {
    }

    private static byte[] deflate(byte[] data) {
        Deflater deflater = new Deflater(Deflater.BEST_COMPRESSION, true);
        deflater.setInput(data);
        deflater.finish();
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] buffer = new byte[8192];
        while (!deflater.finished()) {
            out.write(buffer, 0, deflater.deflate(buffer));
        }
        deflater.end();
        return out.toByteArray();
    }

    private static byte[] rawZip(List<Raw> items) {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        ByteArrayOutputStream central = new ByteArrayOutputStream();
        List<Integer> offsets = new ArrayList<>();
        for (Raw item : items) {
            byte[] name = item.name().getBytes(StandardCharsets.UTF_8);
            CRC32 crc = new CRC32();
            crc.update(item.plain());
            offsets.add(out.size());
            le32(out, 0x04034b50);
            le16(out, 20);
            le16(out, 0x0800);
            le16(out, 8);
            le32(out, 0);
            le32(out, crc.getValue());
            le32(out, item.stored().length);
            le32(out, item.plain().length);
            le16(out, name.length);
            le16(out, 0);
            out.writeBytes(name);
            out.writeBytes(item.stored());
            le32(central, 0x02014b50);
            le16(central, 20);
            le16(central, 20);
            le16(central, 0x0800);
            le16(central, 8);
            le32(central, 0);
            le32(central, crc.getValue());
            le32(central, item.stored().length);
            le32(central, item.plain().length);
            le16(central, name.length);
            le16(central, 0);
            le16(central, 0);
            le16(central, 0);
            le16(central, 0);
            le32(central, 0);
            le32(central, offsets.get(offsets.size() - 1));
            central.writeBytes(name);
        }
        int centralOffset = out.size();
        byte[] directory = central.toByteArray();
        out.writeBytes(directory);
        le32(out, 0x06054b50);
        le16(out, 0);
        le16(out, 0);
        le16(out, items.size());
        le16(out, items.size());
        le32(out, directory.length);
        le32(out, centralOffset);
        le16(out, 0);
        return out.toByteArray();
    }

    private static void le16(ByteArrayOutputStream out, int value) {
        out.write(value & 0xFF);
        out.write((value >>> 8) & 0xFF);
    }

    private static void le32(ByteArrayOutputStream out, long value) {
        for (int i = 0; i < 4; i++) {
            out.write((int) (value >>> (8 * i)) & 0xFF);
        }
    }

    private static byte[] single(String name, String content) {
        Map<String, byte[]> items = entries();
        items.put(name, text(content));
        return zip(items);
    }

    private static void assertRejected(byte[] archive, String reason) {
        UploadRejectedException error = assertThrows(UploadRejectedException.class,
                () -> ProjectArchiveReader.read(archive, "cobol"));
        assertEquals(reason, error.reason(), error.details().toString());
        assertEquals(400, error.status());
    }
}
