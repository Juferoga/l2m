package pro.juferoga.migrador.controller;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;

import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.UploadRejectedException;
import pro.juferoga.migrador.model.ProjectUpload;

class ProjectControllerTest {

    private static final String BOUNDARY = "frontera-ficticia-123";

    @Test
    void mapsMultipartPartsToUpload() {
        byte[] zip = {'P', 'K', 5, 6};
        ProjectUpload upload = ProjectController.upload("multipart/form-data; boundary=" + BOUNDARY,
                body(zip, "projectName", "demo"));
        assertEquals("cobol", upload.sourceLanguage());
        assertEquals("java", upload.targetLanguage());
        assertEquals("demo", upload.projectName());
        assertEquals("cooperativa.zip", upload.fileName());
        assertArrayEquals(zip, upload.archive());
    }

    @Test
    void sampleIdFieldIsAccepted() {
        ProjectUpload upload = ProjectController.upload("multipart/form-data; boundary=" + BOUNDARY,
                body(null, "sampleId", "cooperativa-cobol"));
        assertEquals("cooperativa-cobol", upload.sampleId());
        assertNull(upload.archive());
    }

    @Test
    void retainFieldIsAccepted() {
        ProjectUpload upload = ProjectController.upload("multipart/form-data; boundary=" + BOUNDARY,
                body(new byte[] {'P', 'K'}, "retain", "false"));
        assertEquals("false", upload.retain());
        assertFalse(upload.kept());
    }

    @Test
    void displayFieldIsAccepted() {
        ProjectUpload upload = ProjectController.upload("multipart/form-data; boundary=" + BOUNDARY,
                body(new byte[] {'P', 'K'}, "display", "stdout"));
        assertEquals("stdout", upload.display());
    }

    @Test
    void missingFileLeavesArchiveNullForValidation() {
        ProjectUpload upload = ProjectController.upload("multipart/form-data; boundary=" + BOUNDARY,
                body(null, "projectName", "demo"));
        assertNull(upload.archive());
        assertNull(upload.fileName());
    }

    @Test
    void unknownFieldsAreRejected() {
        assertThrows(UploadRejectedException.class, () -> ProjectController.upload(
                "multipart/form-data; boundary=" + BOUNDARY, body(null, "code", "IF A > 0")));
    }

    private static byte[] body(byte[] zip, String extraName, String extraValue) {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        write(out, part("sourceLanguage") + "cobol\r\n");
        write(out, part("targetLanguage") + "java\r\n");
        write(out, part(extraName) + extraValue + "\r\n");
        if (zip != null) {
            write(out, "--" + BOUNDARY + "\r\nContent-Disposition: form-data; name=\"file\"; "
                    + "filename=\"cooperativa.zip\"\r\nContent-Type: application/zip\r\n\r\n");
            out.writeBytes(zip);
            write(out, "\r\n");
        }
        write(out, "--" + BOUNDARY + "--\r\n");
        return out.toByteArray();
    }

    private static String part(String name) {
        return "--" + BOUNDARY + "\r\nContent-Disposition: form-data; name=\"" + name + "\"\r\n\r\n";
    }

    private static void write(ByteArrayOutputStream out, String value) {
        out.writeBytes(value.getBytes(StandardCharsets.UTF_8));
    }
}
