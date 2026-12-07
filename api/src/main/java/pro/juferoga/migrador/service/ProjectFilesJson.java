package pro.juferoga.migrador.service;

import com.fasterxml.jackson.core.JsonFactory;
import com.fasterxml.jackson.core.JsonGenerator;
import com.fasterxml.jackson.core.JsonParser;
import com.fasterxml.jackson.core.JsonToken;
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

    private ProjectFilesJson() {
    }

    public static long limit(List<ProjectFile> files) {
        long raw = 2;
        for (ProjectFile file : files) {
            raw += ENTRY_OVERHEAD + 2L * file.path().length();
            if (!file.isIgnored()) {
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
                } else {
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
        List<ProjectFile> files = new ArrayList<>();
        try (JsonParser parser = FACTORY.createParser(json)) {
            if (parser.nextToken() != JsonToken.START_ARRAY) {
                throw new IllegalStateException("files_json no es una lista");
            }
            while (parser.nextToken() == JsonToken.START_OBJECT) {
                String path = null;
                String content = null;
                while (parser.nextToken() == JsonToken.FIELD_NAME) {
                    String field = parser.currentName();
                    parser.nextToken();
                    if ("path".equals(field)) {
                        path = parser.getValueAsString();
                    } else if ("content".equals(field)) {
                        content = parser.getValueAsString();
                    } else {
                        parser.skipChildren();
                    }
                }
                if (path != null) {
                    files.add(new ProjectFile(path, content));
                }
            }
        } catch (IOException exception) {
            throw new UncheckedIOException(exception);
        }
        return files;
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
