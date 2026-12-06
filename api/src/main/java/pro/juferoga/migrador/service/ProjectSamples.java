package pro.juferoga.migrador.service;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.charset.StandardCharsets;
import java.util.Optional;
import java.util.zip.CRC32;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;

public final class ProjectSamples {

    public record Sample(String id, String sourceLanguage, byte[] archive) {
    }

    private ProjectSamples() {
    }

    public static Optional<Sample> find(String json, String id, ObjectMapper mapper) {
        if (json == null || id == null) {
            return Optional.empty();
        }
        JsonNode root;
        try {
            root = mapper.readTree(json);
        } catch (IOException exception) {
            return Optional.empty();
        }
        if (root == null || !root.isArray()) {
            return Optional.empty();
        }
        for (JsonNode sample : root) {
            if (!id.equals(sample.path("id").asText(null))) {
                continue;
            }
            JsonNode files = sample.path("files");
            if (!files.isArray()) {
                return Optional.empty();
            }
            return Optional.of(new Sample(id, sample.path("sourceLanguage").asText(""), zip(files)));
        }
        return Optional.empty();
    }

    static byte[] zip(JsonNode files) {
        ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        try (ZipOutputStream zip = new ZipOutputStream(buffer, StandardCharsets.UTF_8)) {
            for (JsonNode file : files) {
                String path = file.path("path").asText("");
                byte[] data = file.path("content").asText("").getBytes(StandardCharsets.UTF_8);
                CRC32 crc = new CRC32();
                crc.update(data);
                ZipEntry entry = new ZipEntry(path);
                entry.setMethod(ZipEntry.STORED);
                entry.setSize(data.length);
                entry.setCompressedSize(data.length);
                entry.setCrc(crc.getValue());
                zip.putNextEntry(entry);
                zip.write(data);
                zip.closeEntry();
            }
        } catch (IOException | IllegalArgumentException exception) {
            return new byte[0];
        }
        return buffer.toByteArray();
    }
}
