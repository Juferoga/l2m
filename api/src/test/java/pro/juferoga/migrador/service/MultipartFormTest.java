package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;

import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.Set;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.UploadRejectedException;

class MultipartFormTest {

    static final String BOUNDARY = "----Frontera7MA4YWxkTrZu0gW";
    static final String TYPE = "multipart/form-data; boundary=" + BOUNDARY;
    static final Set<String> FILES = Set.of("file");
    static final Set<String> FIELDS = Set.of("sourceLanguage", "targetLanguage", "projectName");

    @Test
    void parsesFieldsAndBinaryFileWithFileName() {
        byte[] zip = {'P', 'K', 3, 4, '\r', '\n', '-', '-', 0, (byte) 0xFF};
        byte[] body = new Body().field("sourceLanguage", "cobol").field("targetLanguage", "java")
                .file("file", "cooperativa cobol.zip", zip).end();
        MultipartForm form = MultipartForm.parse(TYPE, body, FILES, FIELDS);
        assertEquals("cobol", form.field("sourceLanguage"));
        assertEquals("java", form.field("targetLanguage"));
        assertNull(form.field("projectName"));
        assertEquals("cooperativa cobol.zip", form.part("file").fileName());
        assertArrayEquals(zip, form.part("file").data());
    }

    @Test
    void acceptsQuotedBoundaryAndPreamble() {
        byte[] body = concat("preambulo\r\n".getBytes(StandardCharsets.US_ASCII),
                new Body().field("projectName", "demo").end());
        MultipartForm form = MultipartForm.parse("multipart/form-data; charset=utf-8; boundary=\"" + BOUNDARY + "\"",
                body, FILES, FIELDS);
        assertEquals("demo", form.field("projectName"));
    }

    @Test
    void rejectsMalformedInput() {
        assertInvalid(null, new Body().field("projectName", "x").end());
        assertInvalid("application/json", new Body().field("projectName", "x").end());
        assertInvalid("multipart/form-data", new Body().field("projectName", "x").end());
        assertInvalid(TYPE, new byte[0]);
        assertInvalid(TYPE, "sin delimitadores".getBytes(StandardCharsets.US_ASCII));
        assertInvalid(TYPE, ("--" + BOUNDARY + "\r\nContent-Disposition: form-data; name=\"projectName\"\r\n\r\nx")
                .getBytes(StandardCharsets.US_ASCII));
        assertInvalid(TYPE, new Body().field("projectName", "a").field("projectName", "b").end());
        assertInvalid(TYPE, new Body().field("otro", "a").end());
        assertInvalid(TYPE, new Body().field("projectName", "x".repeat(MultipartForm.MAX_FIELD_BYTES + 1)).end());
    }

    @Test
    void findsPatternsAcrossPartialMatches() {
        byte[] data = "aaab--b--bound".getBytes(StandardCharsets.US_ASCII);
        assertEquals(7, MultipartForm.indexOf(data, "--bound".getBytes(StandardCharsets.US_ASCII), 0, data.length));
        assertEquals(-1, MultipartForm.indexOf(data, "--x".getBytes(StandardCharsets.US_ASCII), 0, data.length));
    }

    private static void assertInvalid(String type, byte[] body) {
        UploadRejectedException error = assertThrows(UploadRejectedException.class,
                () -> MultipartForm.parse(type, body, FILES, FIELDS));
        assertEquals("multipart_invalid", error.reason());
        assertEquals(400, error.status());
    }

    private static byte[] concat(byte[] first, byte[] second) {
        byte[] result = new byte[first.length + second.length];
        System.arraycopy(first, 0, result, 0, first.length);
        System.arraycopy(second, 0, result, first.length, second.length);
        return result;
    }

    static final class Body {

        private final ByteArrayOutputStream out = new ByteArrayOutputStream();

        Body field(String name, String value) {
            write("--" + BOUNDARY + "\r\nContent-Disposition: form-data; name=\"" + name + "\"\r\n\r\n" + value
                    + "\r\n");
            return this;
        }

        Body file(String name, String fileName, byte[] data) {
            write("--" + BOUNDARY + "\r\nContent-Disposition: form-data; name=\"" + name + "\"; filename=\""
                    + fileName + "\"\r\nContent-Type: application/zip\r\n\r\n");
            out.writeBytes(data);
            write("\r\n");
            return this;
        }

        byte[] end() {
            write("--" + BOUNDARY + "--\r\n");
            return out.toByteArray();
        }

        private void write(String value) {
            out.writeBytes(value.getBytes(StandardCharsets.UTF_8));
        }
    }
}
