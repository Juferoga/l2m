package pro.juferoga.migrador.service;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.zip.CRC32;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;

final class ZipFixtures {

    static final int CEN_FLAGS = 8;
    static final int CEN_EXTERNAL_ATTRIBUTES = 38;
    static final int LOC_FLAGS = 6;

    private ZipFixtures() {
    }

    static Map<String, byte[]> entries() {
        return new LinkedHashMap<>();
    }

    static byte[] text(String value) {
        return value.getBytes(StandardCharsets.UTF_8);
    }

    static byte[] zip(Map<String, byte[]> entries) {
        return build(entries, false);
    }

    static byte[] stored(Map<String, byte[]> entries) {
        return build(entries, true);
    }

    private static byte[] build(Map<String, byte[]> entries, boolean stored) {
        ByteArrayOutputStream buffer = new ByteArrayOutputStream();
        try (ZipOutputStream zip = new ZipOutputStream(buffer, StandardCharsets.UTF_8)) {
            for (Map.Entry<String, byte[]> item : entries.entrySet()) {
                ZipEntry entry = new ZipEntry(item.getKey());
                byte[] data = item.getValue() == null ? new byte[0] : item.getValue();
                if (stored) {
                    CRC32 crc = new CRC32();
                    crc.update(data);
                    entry.setMethod(ZipEntry.STORED);
                    entry.setSize(data.length);
                    entry.setCompressedSize(data.length);
                    entry.setCrc(crc.getValue());
                }
                zip.putNextEntry(entry);
                zip.write(data);
                zip.closeEntry();
            }
        } catch (IOException exception) {
            throw new UncheckedIOException(exception);
        }
        return buffer.toByteArray();
    }

    static List<Integer> centralHeaders(byte[] zip) {
        int eocd = zip.length - 22;
        int count = u16(zip, eocd + 10);
        int position = (int) u32(zip, eocd + 16);
        List<Integer> offsets = new ArrayList<>();
        for (int i = 0; i < count; i++) {
            offsets.add(position);
            position += 46 + u16(zip, position + 28) + u16(zip, position + 30) + u16(zip, position + 32);
        }
        return offsets;
    }

    static int localHeader(byte[] zip, int entry) {
        return (int) u32(zip, centralHeaders(zip).get(entry) + 42);
    }

    static byte[] withExternalAttributes(byte[] zip, int entry, long attributes) {
        byte[] copy = zip.clone();
        put32(copy, centralHeaders(copy).get(entry) + CEN_EXTERNAL_ATTRIBUTES, attributes);
        return copy;
    }

    static byte[] withEncryptedFlag(byte[] zip, int entry) {
        byte[] copy = zip.clone();
        int central = centralHeaders(copy).get(entry) + CEN_FLAGS;
        put16(copy, central, u16(copy, central) | 1);
        int local = localHeader(copy, entry) + LOC_FLAGS;
        put16(copy, local, u16(copy, local) | 1);
        return copy;
    }

    static byte[] withRenamedEntry(byte[] zip, int entry, String sameLengthName) {
        byte[] copy = zip.clone();
        byte[] name = sameLengthName.getBytes(StandardCharsets.UTF_8);
        int central = centralHeaders(copy).get(entry);
        int local = localHeader(copy, entry);
        if (u16(copy, central + 28) != name.length) {
            throw new IllegalArgumentException("el nombre debe tener la misma longitud");
        }
        System.arraycopy(name, 0, copy, central + 46, name.length);
        System.arraycopy(name, 0, copy, local + 30, name.length);
        return copy;
    }

    static int u16(byte[] data, int offset) {
        return (data[offset] & 0xFF) | (data[offset + 1] & 0xFF) << 8;
    }

    static long u32(byte[] data, int offset) {
        return (data[offset] & 0xFFL) | (data[offset + 1] & 0xFFL) << 8 | (data[offset + 2] & 0xFFL) << 16
                | (data[offset + 3] & 0xFFL) << 24;
    }

    private static void put16(byte[] data, int offset, int value) {
        data[offset] = (byte) value;
        data[offset + 1] = (byte) (value >>> 8);
    }

    private static void put32(byte[] data, int offset, long value) {
        for (int i = 0; i < 4; i++) {
            data[offset + i] = (byte) (value >>> (8 * i));
        }
    }
}
