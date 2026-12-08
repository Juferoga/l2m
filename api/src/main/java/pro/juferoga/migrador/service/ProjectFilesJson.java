package pro.juferoga.migrador.service;

import com.fasterxml.jackson.core.JsonFactory;
import com.fasterxml.jackson.core.JsonGenerator;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import java.io.IOException;
import java.io.StringWriter;
import java.io.UncheckedIOException;
import java.io.Writer;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import pro.juferoga.migrador.exception.UploadRejectedException;
import pro.juferoga.migrador.model.ProjectFile;

public final class ProjectFilesJson {

    public static final long MAX_CHARS = 24L * 1024 * 1024;
    public static final int ENTRY_OVERHEAD = 32;

    private static final JsonFactory FACTORY = JsonFactory.builder().build();
    private static final ObjectMapper MAPPER = new ObjectMapper(FACTORY);

    private ProjectFilesJson() {
    }

    public static long limit(List<ProjectFile> files) {
        long raw = 2;
        for (ProjectFile file : files) {
            raw += ENTRY_OVERHEAD + 2L * file.path().length();
            if (file.content() != null) {
                raw += 2L * file.content().length();
            }
        }
        return Math.min(raw, MAX_CHARS);
    }

    public static String write(List<ProjectFile> files) {
        return write(files, limit(files));
    }

    static String write(List<ProjectFile> files, long maxChars) {
        StringWriter buffer = new StringWriter();
        Writer out = new Bounded(buffer, maxChars);
        try (JsonGenerator json = FACTORY.createGenerator(out)) {
            json.writeStartArray();
            for (ProjectFile file : files.stream().sorted(Comparator.comparing(ProjectFile::path)).toList()) {
                json.writeStartObject();
                json.writeStringField("path", file.path());
                if (file.isIgnored()) {
                    json.writeBooleanField("ignored", true);
                }
                if (file.content() != null) {
                    json.writeStringField("content", file.content());
                }
                json.writeEndObject();
            }
            json.writeEndArray();
        } catch (TooLarge exception) {
            throw UploadRejectedException.archive("zip_files_json_too_large",
                    "file: la lista de archivos serializada supera el maximo permitido");
        } catch (IOException exception) {
            throw new UncheckedIOException(exception);
        }
        return buffer.toString();
    }

    public static List<ProjectFile> read(String json) {
        if (json == null || json.isBlank()) {
            return new ArrayList<>();
        }
        try {
            return read(MAPPER.readTree(json));
        } catch (IOException exception) {
            throw new UncheckedIOException(exception);
        }
    }

    public static List<ProjectFile> read(JsonNode files) {
        List<ProjectFile> out = new ArrayList<>();
        if (files == null || !files.isArray()) {
            return out;
        }
        for (JsonNode file : files) {
            JsonNode path = file.get("path");
            if (path == null || !path.isTextual()) {
                continue;
            }
            JsonNode content = file.get("content");
            boolean ignored = file.path("ignored").asBoolean(false);
            if (content == null || !content.isTextual()) {
                out.add(ProjectFile.ignored(path.asText()));
            } else if (ignored) {
                out.add(ProjectFile.data(path.asText(), content.asText()));
            } else {
                out.add(ProjectFile.accepted(path.asText(), content.asText()));
            }
        }
        return out;
    }

    private static final class TooLarge extends IOException {

        private TooLarge() {
            super("files_json demasiado grande");
        }
    }

    private static final class Bounded extends Writer {

        private final StringWriter target;
        private final long max;
        private long written;

        private Bounded(StringWriter target, long max) {
            this.target = target;
            this.max = max;
        }

        @Override
        public void write(char[] chars, int offset, int length) throws IOException {
            written += length;
            if (written > max) {
                throw new TooLarge();
            }
            target.write(chars, offset, length);
        }

        @Override
        public void flush() {
        }

        @Override
        public void close() {
        }
    }
}
