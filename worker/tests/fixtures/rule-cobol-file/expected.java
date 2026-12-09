package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Copia implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Copia.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private String codigo = "    ";
        private BigDecimal monto = BigDecimal.ZERO;
        private String regSalida = "                                        ";
        private String wsEstado = "  ";
        private String wsFin = "N";
        private BigDecimal wsTotal = BigDecimal.ZERO;
        private String salidaEstado = "00";
        private String registroLeido = "";

        void run(String... args) {
            wsEstado = fileOpen("ENTRADA", "entrada.txt", "I", false, false, 0);
            salidaEstado = fileOpen("SALIDA", "salida.txt", "O", false, true, 0);
            if (!"00".equals(wsEstado)) {
                logger.info("NO SE PUDO ABRIR: {}", wsEstado);
                return;
            }
            while (!"S".equals(wsFin)) {
                wsEstado = fileRead("ENTRADA", 11, false, true);
                if (wsEstado.compareTo("10") < 0) {
                    registroLeido = fileRecord("ENTRADA");
                    codigo = registroLeido.substring(0, 4);
                    monto = fitPic(recNum(registroLeido.substring(4, 11), 2), 5, false);
                    wsTotal = fitPic(wsTotal.add(monto), 7, false);
                    regSalida = String.format(Locale.ROOT, "%-40.40s", codigo);
                    salidaEstado = fileWrite("SALIDA", regSalida, 0, 0, true);
                } else if ("10".equals(wsEstado)) {
                    wsFin = "S";
                }
            }
            wsEstado = fileClose("ENTRADA", false);
            salidaEstado = fileClose("SALIDA", true);
            logger.info("TOTAL: {}", fmtPic(wsTotal, 7, 2, false));
        }

        private static BigDecimal fitPic(BigDecimal value, int digits, boolean signed) {
            BigDecimal kept = value.remainder(BigDecimal.TEN.pow(digits));
            return signed ? kept : kept.abs();
        }

        private static String fmtPic(BigDecimal value, int digits, int scale, boolean signed) {
            String text = value.abs().setScale(scale, RoundingMode.DOWN).unscaledValue().toString();
            int width = digits + scale;
            text = "0".repeat(Math.max(0, width - text.length())) + text;
            text = text.substring(text.length() - width);
            if (scale > 0) {
                text = text.substring(0, digits) + "." + text.substring(digits);
            }
            if (!signed) {
                return text;
            }
            return (value.signum() < 0 ? "-" : "+") + text;
        }

        private static final class CobFile {
            final char mode;
            final int width;
            final java.io.Reader in;
            final java.io.Writer out;
            String rest;
            String record = "";
            boolean ended;
            boolean pending;

            CobFile(char mode, java.io.Reader in, java.io.Writer out, int width) {
                this.mode = mode;
                this.width = width;
                this.in = in;
                this.out = out;
            }
        }

        private final Map<String, CobFile> cobFiles = new HashMap<>();

        private static String filePath(String assigned) {
            String path = assigned.strip();
            if (!path.contains("/") && !path.contains("\\")) {
                String key = path.replaceAll("[^A-Za-z0-9_]", "_");
                for (String variable : new String[] {"DD_" + key, "dd_" + key}) {
                    String value = System.getenv(variable);
                    if (value != null && !value.isEmpty()) {
                        return value;
                    }
                }
            }
            return path;
        }

        private static String fileStatus(String name, String status, boolean strict) {
            if (strict && status.charAt(0) >= '1') {
                String reason = switch (status) {
                    case "10" -> "end of file";
                    case "35" -> "file does not exist";
                    case "37" -> "permission denied";
                    case "41" -> "file already open";
                    case "42" -> "file not open";
                    case "46" -> "read after end of file";
                    case "47" -> "input denied";
                    case "48" -> "output denied";
                    default -> "permanent error";
                };
                System.out.flush();
                System.err.println("libcob: error: " + reason + " (status = " + status + ") for file " + name);
                System.exit(1);
            }
            return status;
        }

        private String fileOpen(String name, String assigned, String mode, boolean optional, boolean strict, int fixedWidth) {
            if (cobFiles.containsKey(name)) {
                return fileStatus(name, "41", strict);
            }
            java.io.File file = new java.io.File(filePath(assigned));
            var encoding = fixedWidth > 0 ? java.nio.charset.StandardCharsets.ISO_8859_1
                                        : java.nio.charset.StandardCharsets.UTF_8;
            String status = "00";
            try {
                if (mode.equals("I")) {
                    if (!file.exists()) {
                        if (!optional) {
                            return fileStatus(name, "35", strict);
                        }
                        cobFiles.put(name, new CobFile('I', null, null, fixedWidth));
                        return "05";
                    }
                    if (file.isDirectory() || !file.canRead()) {
                        return fileStatus(name, "37", strict);
                    }
                    java.io.Reader in = new java.io.BufferedReader(new java.io.InputStreamReader(
                            new java.io.FileInputStream(file), encoding));
                    cobFiles.put(name, new CobFile('I', in, null, fixedWidth));
                    return status;
                }
                boolean append = mode.equals("E");
                if (append && !file.exists()) {
                    if (!optional) {
                        return fileStatus(name, "35", strict);
                    }
                    status = "05";
                }
                java.io.File parent = file.getAbsoluteFile().getParentFile();
                if (parent != null && !parent.isDirectory()) {
                    return fileStatus(name, "30", strict);
                }
                if (file.isDirectory() || (file.exists() && !file.canWrite())) {
                    return fileStatus(name, "37", strict);
                }
                java.io.Writer out = new java.io.OutputStreamWriter(
                        new java.io.FileOutputStream(file, append), encoding);
                cobFiles.put(name, new CobFile(append ? 'E' : 'O', null, out, fixedWidth));
                return status;
            } catch (java.io.IOException | SecurityException error) {
                return fileStatus(name, "30", strict);
            }
        }

        private String fileClose(String name, boolean strict) {
            CobFile file = cobFiles.remove(name);
            if (file == null) {
                return fileStatus(name, "42", strict);
            }
            try {
                if (file.out != null) {
                    if (file.pending) {
                        file.out.write('\n');
                    }
                    file.out.close();
                }
                if (file.in != null) {
                    file.in.close();
                }
            } catch (java.io.IOException error) {
                return fileStatus(name, "30", strict);
            }
            return "00";
        }

        private String fileRead(String name, int width, boolean strict, boolean atEnd) {
            CobFile file = cobFiles.get(name);
            if (file == null || file.mode != 'I') {
                return fileStatus(name, "47", strict);
            }
            if (file.ended) {
                return fileStatus(name, "46", strict);
            }
            if (file.width > 0) {
                char[] data = java.util.Arrays.copyOf(file.record.toCharArray(), width);
                int count = 0;
                try {
                    if (file.in != null) {
                        while (count < width) {
                            int read = file.in.read(data, count, width - count);
                            if (read == -1) {
                                break;
                            }
                            count += read;
                        }
                    }
                } catch (java.io.IOException error) {
                    return fileStatus(name, "30", strict);
                }
                if (count == 0) {
                    file.ended = true;
                    return atEnd ? "10" : fileStatus(name, "10", strict);
                }
                file.record = new String(data);
                return "00";
            }
            String line = file.rest;
            file.rest = null;
            if (line == null) {
                try {
                    StringBuilder text = new StringBuilder();
                    int ch = file.in == null ? -1 : file.in.read();
                    if (ch == -1) {
                        file.ended = true;
                        return atEnd ? "10" : fileStatus(name, "10", strict);
                    }
                    while (ch != -1 && ch != '\n') {
                        text.append((char) ch);
                        ch = file.in.read();
                    }
                    if (text.length() > 0 && text.charAt(text.length() - 1) == '\r') {
                        text.setLength(text.length() - 1);
                    }
                    line = text.toString();
                } catch (java.io.IOException error) {
                    return fileStatus(name, "30", strict);
                }
            }
            String status = "00";
            if (line.length() > width) {
                file.rest = line.substring(width);
                line = line.substring(0, width);
                status = "06";
            }
            file.record = line + " ".repeat(width - line.length());
            return status;
        }

        private String fileRecord(String name) {
            CobFile file = cobFiles.get(name);
            return file == null ? "" : file.record;
        }

        private String fileWrite(String name, String text, int when, int lines, boolean strict) {
            CobFile file = cobFiles.get(name);
            if (file == null || file.out == null) {
                return fileStatus(name, "48", strict);
            }
            if (file.width > 0) {
                try {
                    int count = Math.min(text.length(), file.width);
                    file.out.write(text, 0, count);
                    file.out.write(" ".repeat(file.width - count));
                    file.out.flush();
                } catch (java.io.IOException error) {
                    return fileStatus(name, "30", strict);
                }
                return "00";
            }
            int end = text.length();
            while (end > 0 && text.charAt(end - 1) == ' ') {
                end--;
            }
            String advance = lines < 0 ? "\f" : lines == 0 ? "\r" : "\n".repeat(lines);
            StringBuilder out = new StringBuilder();
            if (when == 1) {
                out.append(advance);
            }
            out.append(text, 0, end);
            if (when == 2) {
                out.append(advance);
            } else if (when == 0) {
                out.append('\n');
            }
            file.pending = when == 1;
            try {
                file.out.write(out.toString());
                file.out.flush();
            } catch (java.io.IOException error) {
                return fileStatus(name, "30", strict);
            }
            return "00";
        }

        private static BigDecimal recNum(String text, int scale) {
            StringBuilder digits = new StringBuilder("0");
            boolean negative = false;
            for (int at = 0; at < text.length(); at++) {
                char ch = text.charAt(at);
                boolean last = at == text.length() - 1;
                if (ch >= '0' && ch <= '9') {
                    digits.append(ch);
                } else if (last && ch >= 'p' && ch <= 'y') {
                    digits.append((char) (ch - 'p' + '0'));
                    negative = true;
                } else if (last && ch >= 'J' && ch <= 'R') {
                    digits.append((char) (ch - 'J' + '1'));
                    negative = true;
                } else if (last && ch >= 'A' && ch <= 'I') {
                    digits.append((char) (ch - 'A' + '1'));
                } else {
                    digits.append('0');
                    negative = negative || (last && ch == '}');
                }
            }
            BigDecimal value = new BigDecimal(new java.math.BigInteger(digits.toString()), scale);
            return negative ? value.negate() : value;
        }

        private static String recDigits(BigDecimal value, int scale, int width, boolean signed) {
            BigDecimal scaled = value.setScale(scale, RoundingMode.DOWN);
            String text = scaled.unscaledValue().abs().toString();
            text = "0".repeat(Math.max(0, width - text.length())) + text;
            text = text.substring(text.length() - width);
            if (signed && scaled.signum() < 0) {
                char last = (char) (text.charAt(width - 1) - '0' + 'p');
                text = text.substring(0, width - 1) + last;
            }
            return text;
        }
    }
}
