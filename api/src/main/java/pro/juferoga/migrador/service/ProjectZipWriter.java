package pro.juferoga.migrador.service;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.attribute.FileTime;
import java.time.Instant;
import java.util.HashSet;
import java.util.Locale;
import java.util.Set;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;
import org.jboss.logging.Logger;

public final class ProjectZipWriter {

    private static final Logger LOG = Logger.getLogger(ProjectZipWriter.class);

    private ProjectZipWriter() {
    }

    public static byte[] write(JsonNode files, Instant modified) {
        FileTime time = FileTime.from(modified == null ? Instant.EPOCH : modified);
        ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        Set<String> seen = new HashSet<>();
        try (ZipOutputStream zip = new ZipOutputStream(buffer, StandardCharsets.UTF_8)) {
            if (files != null && files.isArray()) {
                for (JsonNode file : files) {
                    String path = file.path("path").isTextual() ? file.get("path").asText() : null;
                    JsonNode content = file.get("content");
                    if (content == null || !content.isTextual() || ProjectArchiveReader.pathProblem(path, true) != null
                            || !seen.add(path.toLowerCase(Locale.ROOT))) {
                        LOG.warn("Archivo del resultado omitido en la descarga por ruta invalida o repetida");
                        continue;
                    }
                    ZipEntry entry = new ZipEntry(path);
                    entry.setLastModifiedTime(time);
                    zip.putNextEntry(entry);
                    zip.write(content.asText().getBytes(StandardCharsets.UTF_8));
                    zip.closeEntry();
                }
            }
        } catch (IOException exception) {
            throw new UncheckedIOException(exception);
        }
        return buffer.toByteArray();
    }
}
