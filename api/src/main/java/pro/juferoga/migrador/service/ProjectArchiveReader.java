package pro.juferoga.migrador.service;

import java.io.ByteArrayOutputStream;
import java.nio.ByteBuffer;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.text.Normalizer;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.regex.Pattern;
import java.util.zip.CRC32;
import java.util.zip.DataFormatException;
import java.util.zip.Inflater;
import pro.juferoga.migrador.exception.UploadRejectedException;
import pro.juferoga.migrador.model.CodeStats;
import pro.juferoga.migrador.model.ProjectArchive;
import pro.juferoga.migrador.model.ProjectFile;

public final class ProjectArchiveReader {

    public static final int MAX_ARCHIVE_BYTES = 5 * 1024 * 1024;
    public static final int MAX_ENTRIES = 200;
    public static final long MAX_TOTAL_BYTES = 20L * 1024 * 1024;
    public static final int MAX_FILE_BYTES = MigrationRequestValidator.MAX_CODE_BYTES;
    public static final int MAX_FILE_LINES = MigrationRequestValidator.MAX_LINES;
    public static final int MAX_RATIO = 100;
    public static final int MAX_DEPTH = 8;
    public static final int MAX_PATH = 255;
    public static final long MAX_SOURCE_BYTES = 8L * 1024 * 1024;
    public static final int RATIO_GRACE_BYTES = 64;

    private static final Pattern WINDOWS_RESERVED = Pattern.compile("^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])$",
            Pattern.CASE_INSENSITIVE);

    public static final Map<String, Set<String>> EXTENSIONS = Map.of(
            "cobol", Set.of("cbl", "cob", "cpy", "cobol"),
            "delphi", Set.of("pas", "dpr", "inc"));

    /**
     * Archivos de datos que acompanan a los fuentes (los que el programa abre con ASSIGN TO, por ejemplo). No se
     * traducen: se guardan tal cual y se copian en la descarga con su ruta original. Solo texto UTF-8 sin caracteres
     * de control (salvo tab, salto de linea, retorno y salto de pagina), con un tope por archivo y otro en total. Lo
     * que no cumple queda como ignorado, igual que antes, sin rechazar el zip.
     */
    public static final Set<String> DATA_EXTENSIONS = Set.of("csv", "txt", "dat", "json");
    public static final int MAX_DATA_FILE_BYTES = 256 * 1024;
    public static final long MAX_DATA_BYTES = 1024L * 1024;

    private static final int EOCD_SIGNATURE = 0x06054b50;
    private static final int CEN_SIGNATURE = 0x02014b50;
    private static final int LOC_SIGNATURE = 0x04034b50;
    private static final int EOCD_SIZE = 22;
    private static final int CEN_SIZE = 46;
    private static final int LOC_SIZE = 30;
    private static final int FLAG_ENCRYPTED = 0x0001;
    private static final int FLAG_STRONG_ENCRYPTION = 0x0040;
    private static final int FLAG_UTF8 = 0x0800;
    private static final int STORED = 0;
    private static final int DEFLATED = 8;
    private static final int S_IFMT = 0170000;
    private static final int S_IFLNK = 0120000;
    private static final int BUFFER = 8192;

    private ProjectArchiveReader() {
    }

    private record Entry(int index, String name, byte[] rawName, int flags, int method, long crc, long compressedSize,
            long size, long externalAttributes, long localOffset) {
    }

    public static ProjectArchive read(byte[] zip, String sourceLanguage) {
        Set<String> extensions = EXTENSIONS.get(sourceLanguage);
        if (extensions == null) {
            throw new IllegalArgumentException("Lenguaje origen no soportado");
        }
        if (zip == null || zip.length == 0) {
            throw UploadRejectedException.archive("zip_invalid", "file: el archivo esta vacio");
        }
        if (zip.length > MAX_ARCHIVE_BYTES) {
            throw UploadRejectedException.tooLarge("zip_too_large", "file: el zip supera el maximo de 5 MiB");
        }
        List<Entry> entries = centralDirectory(zip);
        Set<String> seen = new HashSet<>();
        List<Entry> kept = new ArrayList<>();
        for (Entry entry : entries) {
            checkEntry(entry);
            boolean directory = entry.name().endsWith("/");
            if (!directory && !seen.add(collisionKey(entry.name()))) {
                throw UploadRejectedException.archive("zip_duplicate", describe(entry) + ": ruta repetida");
            }
            if (!directory && !hidden(entry.name())) {
                kept.add(entry);
            }
        }
        long total = 0;
        long sourceBytes = 0;
        long dataBytes = 0;
        int lines = 0;
        int accepted = 0;
        List<ProjectFile> files = new ArrayList<>();
        for (Entry entry : kept) {
            String extension = extension(entry.name());
            boolean source = extensions.contains(extension);
            boolean data = !source && DATA_EXTENSIONS.contains(extension);
            long remaining = MAX_TOTAL_BYTES - total;
            long keepLimit = source ? MAX_FILE_BYTES
                    : data ? Math.min(MAX_DATA_FILE_BYTES, MAX_DATA_BYTES - dataBytes) : -1;
            Extracted extracted = extract(zip, entry, source ? MAX_FILE_BYTES : Long.MAX_VALUE, remaining, keepLimit);
            total += extracted.size();
            if (!source) {
                String text = data ? dataText(extracted.data()) : null;
                if (text == null) {
                    files.add(ProjectFile.ignored(entry.name()));
                } else {
                    dataBytes += extracted.size();
                    files.add(ProjectFile.data(entry.name(), text));
                }
                continue;
            }
            String content = SourceText.stripTrailingEof(decode(extracted.data()));
            SourceText.Problem problem = SourceText.problem(content);
            if (problem == SourceText.Problem.CONTROL) {
                throw UploadRejectedException.archive("zip_control_chars", describe(entry)
                        + ": contiene caracteres de control no permitidos (solo tab, salto de linea, retorno y salto de pagina)");
            }
            if (problem == SourceText.Problem.BIDI) {
                throw UploadRejectedException.archive("zip_bidi", describe(entry)
                        + ": contiene caracteres de control bidireccional (U+202A-U+202E, U+2066-U+2069)");
            }
            int count = CodeStats.lines(content);
            if (count > MAX_FILE_LINES) {
                throw UploadRejectedException.archive("zip_file_too_many_lines",
                        describe(entry) + ": supera el maximo de " + MAX_FILE_LINES + " lineas");
            }
            if (CodeStats.utf8Bytes(content) > MAX_FILE_BYTES) {
                throw UploadRejectedException.archive("zip_file_too_large",
                        describe(entry) + ": supera el maximo de 64 KiB en UTF-8");
            }
            sourceBytes += CodeStats.utf8Bytes(content);
            if (sourceBytes > MAX_SOURCE_BYTES) {
                throw UploadRejectedException.archive("zip_sources_too_large",
                        "file: los archivos fuente superan " + (MAX_SOURCE_BYTES / (1024 * 1024)) + " MiB en total");
            }
            lines += count;
            accepted++;
            files.add(ProjectFile.accepted(entry.name(), content));
        }
        if (accepted == 0) {
            throw UploadRejectedException.archive("zip_empty", "file: el zip no contiene archivos " + sourceLanguage
                    + " (" + String.join(" ", extensions.stream().sorted().map(e -> "." + e).toList()) + ")");
        }
        return new ProjectArchive(sorted(stripCommonRoot(files)), accepted, lines);
    }

    static List<Entry> centralDirectory(byte[] zip) {
        int eocd = findEndOfCentralDirectory(zip);
        if (eocd < 0) {
            throw UploadRejectedException.archive("zip_invalid", "file: no es un zip valido");
        }
        int disk = u16(zip, eocd + 4);
        int centralDisk = u16(zip, eocd + 6);
        int entriesOnDisk = u16(zip, eocd + 8);
        int totalEntries = u16(zip, eocd + 10);
        long centralSize = u32(zip, eocd + 12);
        long centralOffset = u32(zip, eocd + 16);
        if (disk != 0 || centralDisk != 0 || entriesOnDisk != totalEntries) {
            throw UploadRejectedException.archive("zip_invalid", "file: zip en varios volumenes no soportado");
        }
        if (totalEntries == 0xFFFF || centralSize == 0xFFFFFFFFL || centralOffset == 0xFFFFFFFFL) {
            throw UploadRejectedException.archive("zip_invalid", "file: zip64 no soportado");
        }
        if (totalEntries > MAX_ENTRIES) {
            throw UploadRejectedException.archive("zip_too_many_entries",
                    "file: maximo " + MAX_ENTRIES + " entradas en el zip");
        }
        if (totalEntries == 0) {
            throw UploadRejectedException.archive("zip_empty", "file: el zip no tiene entradas");
        }
        long centralEnd = centralOffset + centralSize;
        if (centralEnd > eocd) {
            throw UploadRejectedException.archive("zip_invalid", "file: directorio central fuera de rango");
        }
        List<Entry> entries = new ArrayList<>(totalEntries);
        long position = centralOffset;
        for (int i = 0; i < totalEntries; i++) {
            if (position + CEN_SIZE > centralEnd || u32(zip, (int) position) != CEN_SIGNATURE) {
                throw UploadRejectedException.archive("zip_invalid", "file: directorio central corrupto");
            }
            int p = (int) position;
            int nameLength = u16(zip, p + 28);
            int extraLength = u16(zip, p + 30);
            int commentLength = u16(zip, p + 32);
            long next = position + CEN_SIZE + nameLength + extraLength + commentLength;
            if (next > centralEnd) {
                throw UploadRejectedException.archive("zip_invalid", "file: directorio central corrupto");
            }
            int flags = u16(zip, p + 8);
            byte[] rawName = Arrays.copyOfRange(zip, p + CEN_SIZE, p + CEN_SIZE + nameLength);
            entries.add(new Entry(i + 1, decodeName(rawName, flags), rawName, flags, u16(zip, p + 10),
                    u32(zip, p + 16), u32(zip, p + 20), u32(zip, p + 24), u32(zip, p + 38), u32(zip, p + 42)));
            position = next;
        }
        return entries;
    }

    private static int findEndOfCentralDirectory(byte[] zip) {
        int lowest = Math.max(0, zip.length - EOCD_SIZE - 0xFFFF);
        for (int i = zip.length - EOCD_SIZE; i >= lowest; i--) {
            if (u32(zip, i) == EOCD_SIGNATURE && i + EOCD_SIZE + u16(zip, i + 20) == zip.length) {
                return i;
            }
        }
        return -1;
    }

    private static void checkEntry(Entry entry) {
        if ((entry.flags() & (FLAG_ENCRYPTED | FLAG_STRONG_ENCRYPTION)) != 0) {
            throw UploadRejectedException.archive("zip_encrypted", describe(entry) + ": entrada cifrada");
        }
        if ((((int) (entry.externalAttributes() >>> 16)) & S_IFMT) == S_IFLNK) {
            throw UploadRejectedException.archive("zip_symlink", describe(entry) + ": enlace simbolico");
        }
        String problem = pathProblem(entry.name(), false);
        if (problem != null) {
            throw UploadRejectedException.archive("zip_path", describe(entry) + ": " + problem);
        }
        if (segments(entry.name()).length > MAX_DEPTH) {
            throw UploadRejectedException.archive("zip_depth",
                    describe(entry) + ": profundidad mayor a " + MAX_DEPTH + " niveles");
        }
    }

    public static String pathProblem(String name, boolean output) {
        if (name == null || name.isEmpty()) {
            return "ruta vacia";
        }
        if (name.length() > MAX_PATH) {
            return "ruta de mas de " + MAX_PATH + " caracteres";
        }
        if (name.indexOf('\\') >= 0) {
            return "barra invertida en la ruta";
        }
        if (name.startsWith("/")) {
            return "ruta absoluta";
        }
        if (name.indexOf(':') >= 0) {
            return "letra de unidad o ':' en la ruta";
        }
        for (int i = 0; i < name.length(); i++) {
            char c = name.charAt(i);
            if (c < 0x20 || c == 0x7f) {
                return "caracteres de control en la ruta";
            }
            if (c >= 0x80 && c <= 0x9f) {
                return "caracteres de control C1 en la ruta";
            }
            if (c == '\u200E' || c == '\u200F' || (c >= '\u202A' && c <= '\u202E')
                    || (c >= '\u2066' && c <= '\u2069')) {
                return "caracteres bidireccionales en la ruta";
            }
        }
        String trimmed = !output && name.endsWith("/") ? name.substring(0, name.length() - 1) : name;
        for (String segment : trimmed.split("/", -1)) {
            if (segment.isEmpty() || segment.equals(".")) {
                return "segmento vacio en la ruta";
            }
            if (segment.equals("..")) {
                return "segmento '..' en la ruta";
            }
            if (!output && (segment.endsWith(".") || segment.endsWith(" "))) {
                return "segmento terminado en punto o espacio";
            }
            if (!output && windowsReserved(segment)) {
                return "nombre reservado de Windows";
            }
        }
        return null;
    }

    static boolean windowsReserved(String segment) {
        int dot = segment.indexOf('.');
        String base = (dot < 0 ? segment : segment.substring(0, dot)).stripTrailing();
        return WINDOWS_RESERVED.matcher(base).matches();
    }

    static String collisionKey(String name) {
        return Normalizer.normalize(name, Normalizer.Form.NFC).toLowerCase(Locale.ROOT);
    }

    private static String[] segments(String name) {
        String trimmed = name.endsWith("/") ? name.substring(0, name.length() - 1) : name;
        return trimmed.split("/");
    }

    private static boolean hidden(String name) {
        for (String segment : segments(name)) {
            if (segment.startsWith(".") || segment.equals("__MACOSX")) {
                return true;
            }
        }
        return false;
    }

    static String extension(String name) {
        String file = name.substring(name.lastIndexOf('/') + 1);
        int dot = file.lastIndexOf('.');
        return dot <= 0 ? "" : file.substring(dot + 1).toLowerCase(Locale.ROOT);
    }

    private record Extracted(byte[] data, long size) {
    }

    /** keepLimit: bytes que se guardan en memoria; negativo para no guardar nada; si se supera, data queda null. */
    private static Extracted extract(byte[] zip, Entry entry, long fileLimit, long totalRemaining, long keepLimit) {
        long offset = entry.localOffset();
        if (offset + LOC_SIZE > zip.length || u32(zip, (int) offset) != LOC_SIGNATURE) {
            throw UploadRejectedException.archive("zip_invalid", describe(entry) + ": cabecera local corrupta");
        }
        int local = (int) offset;
        int localFlags = u16(zip, local + 6);
        int localMethod = u16(zip, local + 8);
        int nameLength = u16(zip, local + 26);
        int extraLength = u16(zip, local + 28);
        long dataStart = offset + LOC_SIZE + nameLength + extraLength;
        if ((localFlags & (FLAG_ENCRYPTED | FLAG_STRONG_ENCRYPTION)) != 0) {
            throw UploadRejectedException.archive("zip_encrypted", describe(entry) + ": entrada cifrada");
        }
        if (localMethod != entry.method() || nameLength != entry.rawName().length
                || !Arrays.equals(zip, local + LOC_SIZE, local + LOC_SIZE + nameLength, entry.rawName(), 0,
                        nameLength)) {
            throw UploadRejectedException.archive("zip_invalid",
                    describe(entry) + ": la cabecera local no coincide con el directorio central");
        }
        long dataEnd = dataStart + entry.compressedSize();
        if (dataEnd > zip.length) {
            throw UploadRejectedException.archive("zip_invalid", describe(entry) + ": datos fuera de rango");
        }
        Meter meter = new Meter(entry, fileLimit, totalRemaining, keepLimit);
        if (entry.method() == STORED) {
            if (entry.compressedSize() != entry.size()) {
                throw UploadRejectedException.archive("zip_invalid", describe(entry) + ": tamanos inconsistentes");
            }
            meter.accept(zip, (int) dataStart, (int) entry.compressedSize(), entry.compressedSize());
        } else if (entry.method() == DEFLATED) {
            inflate(zip, (int) dataStart, (int) entry.compressedSize(), meter);
        } else {
            throw UploadRejectedException.archive("zip_invalid",
                    describe(entry) + ": metodo de compresion no soportado");
        }
        if (meter.crc.getValue() != entry.crc() || meter.produced != entry.size()) {
            throw UploadRejectedException.archive("zip_invalid", describe(entry) + ": datos corruptos");
        }
        return new Extracted(meter.out == null ? null : meter.out.toByteArray(), meter.produced);
    }

    private static void inflate(byte[] zip, int start, int length, Meter meter) {
        Inflater inflater = new Inflater(true);
        try {
            inflater.setInput(zip, start, length);
            byte[] buffer = new byte[BUFFER];
            while (!inflater.finished()) {
                int count = inflater.inflate(buffer);
                if (count > 0) {
                    meter.accept(buffer, 0, count, inflater.getBytesRead());
                } else if (inflater.needsInput() || inflater.needsDictionary()) {
                    throw UploadRejectedException.archive("zip_invalid", describe(meter.entry) + ": datos truncados");
                }
            }
            if (inflater.getRemaining() != 0 || inflater.getBytesRead() != length) {
                throw UploadRejectedException.archive("zip_invalid",
                        describe(meter.entry) + ": sobran datos despues del flujo comprimido");
            }
        } catch (DataFormatException exception) {
            throw UploadRejectedException.archive("zip_invalid", describe(meter.entry) + ": datos corruptos");
        } finally {
            inflater.end();
        }
    }

    private static final class Meter {

        private final Entry entry;
        private final long fileLimit;
        private final long totalRemaining;
        private final long keepLimit;
        private ByteArrayOutputStream out;
        private final CRC32 crc = new CRC32();
        private long produced;

        private Meter(Entry entry, long fileLimit, long totalRemaining, long keepLimit) {
            this.entry = entry;
            this.fileLimit = fileLimit;
            this.totalRemaining = totalRemaining;
            this.keepLimit = keepLimit;
            this.out = keepLimit >= 0 ? new ByteArrayOutputStream() : null;
        }

        private void accept(byte[] data, int offset, int length, long consumed) {
            produced += length;
            if (entry.method() == DEFLATED && produced > Math.max(consumed, RATIO_GRACE_BYTES) * MAX_RATIO) {
                throw UploadRejectedException.archive("zip_ratio",
                        describe(entry) + ": razon de compresion mayor a " + MAX_RATIO);
            }
            if (produced > totalRemaining) {
                throw UploadRejectedException.archive("zip_uncompressed_too_large",
                        "file: supera el maximo de 20 MiB descomprimido en total");
            }
            if (produced > fileLimit) {
                throw UploadRejectedException.archive("zip_file_too_large",
                        describe(entry) + ": supera el maximo de 64 KiB");
            }
            crc.update(data, offset, length);
            if (out != null && produced > keepLimit) {
                out = null;
            }
            if (out != null) {
                out.write(data, offset, length);
            }
        }
    }

    static String dataText(byte[] data) {
        if (data == null) {
            return null;
        }
        String text;
        try {
            text = StandardCharsets.UTF_8.newDecoder()
                    .onMalformedInput(CodingErrorAction.REPORT)
                    .onUnmappableCharacter(CodingErrorAction.REPORT)
                    .decode(ByteBuffer.wrap(data))
                    .toString();
        } catch (CharacterCodingException exception) {
            return null;
        }
        return SourceText.problem(text) == null ? text : null;
    }

    static String decode(byte[] data) {
        int offset = data.length >= 3 && (data[0] & 0xFF) == 0xEF && (data[1] & 0xFF) == 0xBB
                && (data[2] & 0xFF) == 0xBF ? 3 : 0;
        try {
            return StandardCharsets.UTF_8.newDecoder()
                    .onMalformedInput(CodingErrorAction.REPORT)
                    .onUnmappableCharacter(CodingErrorAction.REPORT)
                    .decode(ByteBuffer.wrap(data, offset, data.length - offset))
                    .toString();
        } catch (CharacterCodingException exception) {
            return new String(data, StandardCharsets.ISO_8859_1);
        }
    }

    private static String decodeName(byte[] raw, int flags) {
        try {
            return StandardCharsets.UTF_8.newDecoder()
                    .onMalformedInput(CodingErrorAction.REPORT)
                    .onUnmappableCharacter(CodingErrorAction.REPORT)
                    .decode(ByteBuffer.wrap(raw))
                    .toString();
        } catch (CharacterCodingException exception) {
            if ((flags & FLAG_UTF8) != 0) {
                return "\u0000";
            }
            return new String(raw, StandardCharsets.ISO_8859_1);
        }
    }

    static List<ProjectFile> stripCommonRoot(List<ProjectFile> files) {
        String root = null;
        for (ProjectFile file : files) {
            if (file.isIgnored()) {
                continue;
            }
            int slash = file.path().indexOf('/');
            if (slash <= 0) {
                return files;
            }
            String first = file.path().substring(0, slash + 1);
            if (root == null) {
                root = first;
            } else if (!root.equals(first)) {
                return files;
            }
        }
        if (root == null) {
            return files;
        }
        String prefix = root;
        List<ProjectFile> stripped = files.stream()
                .map(file -> file.path().startsWith(prefix) ? file.withPath(file.path().substring(prefix.length()))
                        : file)
                .toList();
        Set<String> unique = new HashSet<>();
        for (ProjectFile file : stripped) {
            if (!unique.add(collisionKey(file.path()))) {
                return files;
            }
        }
        return stripped;
    }

    private static List<ProjectFile> sorted(List<ProjectFile> files) {
        return files.stream().sorted(Comparator.comparing(ProjectFile::path)).toList();
    }

    private static String describe(Entry entry) {
        StringBuilder safe = new StringBuilder();
        String name = entry.name();
        for (int i = 0; i < name.length() && safe.length() < 100; i++) {
            char c = name.charAt(i);
            boolean unsafe = c < 0x20 || (c >= 0x7f && c <= 0x9f) || c == '\u200E' || c == '\u200F'
                    || (c >= '\u202A' && c <= '\u202E') || (c >= '\u2066' && c <= '\u2069');
            safe.append(unsafe ? '?' : c);
        }
        return "entrada " + entry.index() + " (" + safe + ")";
    }

    private static int u16(byte[] data, int offset) {
        if (offset < 0 || offset + 2 > data.length) {
            throw UploadRejectedException.archive("zip_invalid", "file: zip truncado");
        }
        return (data[offset] & 0xFF) | (data[offset + 1] & 0xFF) << 8;
    }

    private static long u32(byte[] data, int offset) {
        if (offset < 0 || offset + 4 > data.length) {
            throw UploadRejectedException.archive("zip_invalid", "file: zip truncado");
        }
        return (data[offset] & 0xFFL) | (data[offset + 1] & 0xFFL) << 8 | (data[offset + 2] & 0xFFL) << 16
                | (data[offset + 3] & 0xFFL) << 24;
    }
}
