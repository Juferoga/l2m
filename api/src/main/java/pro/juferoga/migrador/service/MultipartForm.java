package pro.juferoga.migrador.service;

import java.nio.ByteBuffer;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import pro.juferoga.migrador.exception.UploadRejectedException;

public final class MultipartForm {

    public static final int MAX_PARTS = 8;
    public static final int MAX_HEADER_BYTES = 2048;
    public static final int MAX_FIELD_BYTES = 256;
    public static final int MAX_BOUNDARY = 70;

    private static final byte[] CRLF = {'\r', '\n'};
    private static final byte[] HEADER_END = {'\r', '\n', '\r', '\n'};

    private final Map<String, Part> parts;

    private MultipartForm(Map<String, Part> parts) {
        this.parts = parts;
    }

    public record Part(String name, String fileName, byte[] data) {
    }

    public String field(String name) {
        Part part = parts.get(name);
        return part == null ? null : new String(part.data(), StandardCharsets.UTF_8);
    }

    public Part part(String name) {
        return parts.get(name);
    }

    public static MultipartForm parse(String contentType, byte[] body, Set<String> fileFields,
            Set<String> textFields) {
        String boundary = boundary(contentType);
        if (body == null || body.length == 0) {
            throw UploadRejectedException.multipart("body: es obligatorio");
        }
        byte[] delimiter = ("--" + boundary).getBytes(StandardCharsets.US_ASCII);
        byte[] separator = concat(CRLF, delimiter);
        int position;
        if (startsWith(body, 0, delimiter)) {
            position = delimiter.length;
        } else {
            int found = indexOf(body, separator, 0, body.length);
            if (found < 0) {
                throw UploadRejectedException.multipart("body: no se encontro el delimitador multipart");
            }
            position = found + separator.length;
        }
        Map<String, Part> parts = new LinkedHashMap<>();
        while (true) {
            if (startsWith(body, position, new byte[] {'-', '-'})) {
                return new MultipartForm(parts);
            }
            while (position < body.length && (body[position] == ' ' || body[position] == '\t')) {
                position++;
            }
            if (!startsWith(body, position, CRLF)) {
                throw UploadRejectedException.multipart("body: delimitador multipart mal formado");
            }
            position += CRLF.length;
            int headerEnd = indexOf(body, HEADER_END, position,
                    Math.min(body.length, position + MAX_HEADER_BYTES + HEADER_END.length));
            if (headerEnd < 0) {
                throw UploadRejectedException.multipart("body: cabeceras de parte ausentes o demasiado largas");
            }
            String[] disposition = disposition(new String(body, position, headerEnd - position,
                    StandardCharsets.UTF_8));
            int dataStart = headerEnd + HEADER_END.length;
            int dataEnd = indexOf(body, separator, dataStart, body.length);
            if (dataEnd < 0) {
                throw UploadRejectedException.multipart("body: falta el delimitador de cierre");
            }
            String name = disposition[0];
            if (parts.size() >= MAX_PARTS) {
                throw UploadRejectedException.multipart("body: demasiadas partes");
            }
            if (!fileFields.contains(name) && !textFields.contains(name)) {
                throw UploadRejectedException.multipart("campo no permitido en el formulario");
            }
            if (parts.containsKey(name)) {
                throw UploadRejectedException.multipart(name + ": aparece mas de una vez");
            }
            int length = dataEnd - dataStart;
            if (textFields.contains(name)) {
                if (length > MAX_FIELD_BYTES) {
                    throw UploadRejectedException.multipart(name + ": maximo " + MAX_FIELD_BYTES + " bytes");
                }
                if (!validUtf8(body, dataStart, length)) {
                    throw UploadRejectedException.multipart(name + ": debe ser texto UTF-8");
                }
            }
            parts.put(name, new Part(name, disposition[1], Arrays.copyOfRange(body, dataStart, dataEnd)));
            position = dataEnd + separator.length;
        }
    }

    static String boundary(String contentType) {
        if (contentType == null
                || !contentType.strip().toLowerCase(Locale.ROOT).startsWith("multipart/form-data")) {
            throw UploadRejectedException.multipart("Content-Type: debe ser multipart/form-data");
        }
        for (String parameter : splitParameters(contentType)) {
            int equals = parameter.indexOf('=');
            if (equals > 0 && parameter.substring(0, equals).strip().equalsIgnoreCase("boundary")) {
                String value = unquote(parameter.substring(equals + 1).strip());
                if (value.isEmpty() || value.length() > MAX_BOUNDARY || !isAscii(value)) {
                    break;
                }
                return value;
            }
        }
        throw UploadRejectedException.multipart("Content-Type: boundary ausente o invalido");
    }

    private static String[] disposition(String headers) {
        for (String line : headers.split("\r\n")) {
            int colon = line.indexOf(':');
            if (colon <= 0 || !line.substring(0, colon).strip().equalsIgnoreCase("Content-Disposition")) {
                continue;
            }
            String value = line.substring(colon + 1).strip();
            if (!value.toLowerCase(Locale.ROOT).startsWith("form-data")) {
                break;
            }
            String name = null;
            String fileName = null;
            for (String parameter : splitParameters(value)) {
                int equals = parameter.indexOf('=');
                if (equals <= 0) {
                    continue;
                }
                String key = parameter.substring(0, equals).strip().toLowerCase(Locale.ROOT);
                String raw = unquote(parameter.substring(equals + 1).strip());
                if (key.equals("name")) {
                    name = raw;
                } else if (key.equals("filename")) {
                    fileName = raw;
                }
            }
            if (name == null || name.isEmpty()) {
                break;
            }
            return new String[] {name, fileName};
        }
        throw UploadRejectedException.multipart("body: parte sin Content-Disposition form-data valido");
    }

    private static List<String> splitParameters(String value) {
        List<String> result = new ArrayList<>();
        StringBuilder current = new StringBuilder();
        boolean quoted = false;
        int start = value.indexOf(';');
        if (start < 0) {
            return result;
        }
        for (int i = start + 1; i < value.length(); i++) {
            char c = value.charAt(i);
            if (quoted && c == '\\' && i + 1 < value.length()) {
                current.append(c).append(value.charAt(++i));
                continue;
            }
            if (c == '"') {
                quoted = !quoted;
            }
            if (c == ';' && !quoted) {
                result.add(current.toString());
                current.setLength(0);
            } else {
                current.append(c);
            }
        }
        result.add(current.toString());
        return result;
    }

    private static String unquote(String value) {
        if (value.length() >= 2 && value.startsWith("\"") && value.endsWith("\"")) {
            StringBuilder out = new StringBuilder();
            for (int i = 1; i < value.length() - 1; i++) {
                char c = value.charAt(i);
                if (c == '\\' && i + 1 < value.length() - 1) {
                    c = value.charAt(++i);
                }
                out.append(c);
            }
            return out.toString();
        }
        return value;
    }

    private static boolean isAscii(String value) {
        return value.chars().allMatch(c -> c > 0x20 && c < 0x7f || c == ' ');
    }

    private static boolean validUtf8(byte[] data, int offset, int length) {
        try {
            StandardCharsets.UTF_8.newDecoder()
                    .onMalformedInput(CodingErrorAction.REPORT)
                    .onUnmappableCharacter(CodingErrorAction.REPORT)
                    .decode(ByteBuffer.wrap(data, offset, length));
            return true;
        } catch (CharacterCodingException exception) {
            return false;
        }
    }

    private static boolean startsWith(byte[] data, int offset, byte[] prefix) {
        if (offset < 0 || offset + prefix.length > data.length) {
            return false;
        }
        for (int i = 0; i < prefix.length; i++) {
            if (data[offset + i] != prefix[i]) {
                return false;
            }
        }
        return true;
    }

    static int indexOf(byte[] data, byte[] pattern, int from, int to) {
        int[] failure = new int[pattern.length];
        for (int i = 1, k = 0; i < pattern.length; i++) {
            while (k > 0 && pattern[i] != pattern[k]) {
                k = failure[k - 1];
            }
            if (pattern[i] == pattern[k]) {
                k++;
            }
            failure[i] = k;
        }
        for (int i = from, k = 0; i < to; i++) {
            while (k > 0 && data[i] != pattern[k]) {
                k = failure[k - 1];
            }
            if (data[i] == pattern[k]) {
                k++;
            }
            if (k == pattern.length) {
                return i - pattern.length + 1;
            }
        }
        return -1;
    }

    private static byte[] concat(byte[] first, byte[] second) {
        byte[] result = Arrays.copyOf(first, first.length + second.length);
        System.arraycopy(second, 0, result, first.length, second.length);
        return result;
    }
}
