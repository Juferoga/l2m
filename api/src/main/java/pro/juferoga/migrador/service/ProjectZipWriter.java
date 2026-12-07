package pro.juferoga.migrador.service;

import com.fasterxml.jackson.databind.JsonNode;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.attribute.FileTime;
import java.time.Instant;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.model.ProjectFile;

/**
 * Arma el zip descargable. Orden y precedencia: primero el codigo generado; despues los fuentes originales en
 * {@code legacy/} con su ruta original, para comparar; al final los archivos de datos del zip subido, en su ruta
 * original desde la raiz del proyecto, que es donde los busca el programa migrado al correr con el comando del
 * README. Si una ruta ya esta ocupada, gana lo que se escribio antes.
 */
public final class ProjectZipWriter {

    public static final String LEGACY_DIR = "legacy/";

    private static final Logger LOG = Logger.getLogger(ProjectZipWriter.class);

    private ProjectZipWriter() {
    }

    public static byte[] write(JsonNode files, List<ProjectFile> uploaded, Instant modified) {
        FileTime time = FileTime.from(modified == null ? Instant.EPOCH : modified);
        ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        Set<String> seen = new HashSet<>();
        try (ZipOutputStream zip = new ZipOutputStream(buffer, StandardCharsets.UTF_8)) {
            if (files != null && files.isArray()) {
                for (JsonNode file : files) {
                    String path = file.path("path").isTextual() ? file.get("path").asText() : null;
                    JsonNode content = file.get("content");
                    if (content == null || !content.isTextual()
                            || !put(zip, seen, path, content.asText(), time)) {
                        LOG.warn("Archivo del resultado omitido en la descarga por ruta invalida o repetida");
                    }
                }
            }
            for (ProjectFile file : uploaded) {
                if (file.content() != null && !file.isIgnored()
                        && !put(zip, seen, LEGACY_DIR + file.path(), file.content(), time)) {
                    LOG.warn("Fuente original omitido en la descarga por ruta invalida o repetida");
                }
            }
            for (ProjectFile file : uploaded) {
                if (file.data() && file.content() != null && !put(zip, seen, file.path(), file.content(), time)) {
                    LOG.warn("Archivo de datos omitido en la descarga por ruta invalida o ya ocupada");
                }
            }
        } catch (IOException exception) {
            throw new UncheckedIOException(exception);
        }
        return buffer.toByteArray();
    }

    private static boolean put(ZipOutputStream zip, Set<String> seen, String path, String content, FileTime time)
            throws IOException {
        if (ProjectArchiveReader.pathProblem(path, true) != null || !seen.add(path.toLowerCase(Locale.ROOT))) {
            return false;
        }
        ZipEntry entry = new ZipEntry(path);
        entry.setLastModifiedTime(time);
        zip.putNextEntry(entry);
        zip.write(content.getBytes(StandardCharsets.UTF_8));
        zip.closeEntry();
        return true;
    }
}
