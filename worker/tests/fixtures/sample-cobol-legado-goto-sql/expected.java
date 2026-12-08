package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.util.Arrays;
import java.util.HashMap;
import java.util.Map;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.dao.DataAccessException;
import org.springframework.dao.EmptyResultDataAccessException;
import org.springframework.dao.IncorrectResultSizeDataAccessException;
import org.springframework.jdbc.core.JdbcTemplate;
import org.springframework.stereotype.Component;

@Component
public class CarteraLegado implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(CarteraLegado.class);

    private final JdbcTemplate jdbcTemplate;

    public CarteraLegado(JdbcTemplate jdbcTemplate) {
        this.jdbcTemplate = jdbcTemplate;
    }

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        // TODO(legacy2modern): COBOL-COPY (linea 12) COPY PARAMETROS.

        private final byte[] _cobol_area_0 = _cobolMemory("3030303030303030303030");
        private String regCliente = "                                                                                ";
        private int wsAccountId = 12345678;
        private BigDecimal[] wsMonthTotal = new BigDecimal[12];
        private int wsIndex = 1;
        private String wsStatus = "00";
        private int sqlcode = 0;
        private String clientesEstado = "00";

        {
            Arrays.fill(wsMonthTotal, BigDecimal.ZERO);
        }

        private SqlResult sqlResult = new SqlResult(0, "00000", null);

        void run(String... args) {
            flujo();
        }

        private int mainLogic() {
            clientesEstado = fileOpen("CLIENTES", "CLIENTES.DAT", "I", false, true, 80);
            sqlResult = sqlQuery("SELECT SALDO FROM CUENTAS WHERE ID = ?", wsAccountId);
            sqlcode = sqlResult.code();
            if (sqlResult.code() == 0) {
                _cobolWriteNumber(_cobol_area_0, 0, 11, "trailing-overpunch", 11, true, sqlDecimal(sqlResult.row()[0], 2).movePointRight(2).toBigInteger());
            }
            if (new BigDecimal(_cobolNumber(java.util.Arrays.copyOfRange(_cobol_area_0, 0, 11), "trailing-overpunch", true), 2).compareTo(BigDecimal.ZERO) < 0) {
                return 1;
            }
            wsMonthTotal[wsIndex - 1] = fitPic(new BigDecimal(_cobolNumber(java.util.Arrays.copyOfRange(_cobol_area_0, 0, 11), "trailing-overpunch", true), 2), 7, false);
            _cobolPrint("" + "SALDO CUENTA " + fmtPic(BigDecimal.valueOf(wsAccountId), 8, 0, false) + ": " + _cobolDisplay(java.util.Arrays.copyOfRange(_cobol_area_0, 0, 11), "trailing-overpunch", 11, 2, true));
            clientesEstado = fileClose("CLIENTES", true);
            return -2;
        }

        private int errorExit() {
            _cobolPrint("" + "SALDO NEGATIVO EN CUENTA " + fmtPic(BigDecimal.valueOf(wsAccountId), 8, 0, false));
            wsStatus = "99";
            return -2;
        }

        private void flujo() {
            int actual = 0;
            int siguiente = 0;
            while (actual >= 0) {
                siguiente = -1;
                switch (actual) {
                    case 0 -> siguiente = mainLogic();
                    case 1 -> siguiente = errorExit();
                }
                if (siguiente == -2) {
                    return;
                } else if (siguiente >= 0) {
                    actual = siguiente;
                } else if (actual >= 1) {
                    return;
                } else {
                    actual++;
                }
            }
        }

        private static byte[] _cobolMemory(String... parts) {
            return java.util.HexFormat.of().parseHex(String.join("", parts));
        }

        private static byte[] _cobolBytes(String text) {
            var bytes = new java.io.ByteArrayOutputStream();
            text.codePoints().forEach(code -> {
                if (code >= 0xE080 && code <= 0xE0FF) {
                    bytes.write(code - 0xE000);
                } else {
                    bytes.writeBytes(Character.toString(code).getBytes(java.nio.charset.StandardCharsets.UTF_8));
                }
            });
            return bytes.toByteArray();
        }

        private static String _cobolText(byte[] data) {
            var text = new StringBuilder(data.length);
            for (byte raw : data) {
                int value = Byte.toUnsignedInt(raw);
                text.append((char) (value < 128 ? value : 0xE000 + value));
            }
            return text.toString();
        }

        private static void _cobolWriteText(byte[] data, int offset, int width, String text) {
            byte[] bytes = _cobolBytes(text);
            int size = Math.min(width, bytes.length);
            System.arraycopy(bytes, 0, data, offset, size);
            java.util.Arrays.fill(data, offset + size, offset + width, (byte) ' ');
        }

        private record _CobolDigits(byte[] data, boolean negative) {}

        private static _CobolDigits _cobolDisplayDigits(byte[] data, String mode) {
            boolean leading = mode.startsWith("leading");
            int at = leading ? 0 : data.length - 1;
            if (mode.endsWith("separate")) {
                byte[] digits = java.util.Arrays.copyOfRange(data, leading ? 1 : 0, leading ? data.length : at);
                return new _CobolDigits(digits, data[at] == '-');
            }
            if (mode.endsWith("overpunch") && data[at] >= 'p' && data[at] <= 'y') {
                byte[] digits = data.clone();
                digits[at] -= 64;
                return new _CobolDigits(digits, true);
            }
            return new _CobolDigits(data, false);
        }

        private static java.math.BigInteger _cobolNumber(byte[] data, String mode, boolean signed) {
            if (mode.equals("binary")) {
                return signed ? new java.math.BigInteger(data) : new java.math.BigInteger(1, data);
            }
            if (mode.equals("packed")) {
                var value = java.math.BigInteger.ZERO;
                var ten = java.math.BigInteger.TEN;
                for (int at = 0; at < data.length; at++) {
                    value = value.multiply(ten).add(java.math.BigInteger.valueOf((data[at] & 255) >> 4));
                    if (at + 1 < data.length) {
                        value = value.multiply(ten).add(java.math.BigInteger.valueOf(data[at] & 15));
                    }
                }
                return signed && (data[data.length - 1] & 15) == 13 ? value.negate() : value;
            }
            var digits = _cobolDisplayDigits(data, mode);
            long value = 0;
            for (byte digit : digits.data()) {
                value = value * 10 + (digit & 15);
            }
            return java.math.BigInteger.valueOf(digits.negative() ? -value : value);
        }

        private static String _cobolPadDigits(String value, int width) {
            return "0".repeat(Math.max(0, width - value.length())) + value;
        }

        private static void _cobolWriteNumber(byte[] data, int offset, int width, String mode, int digits,
                                            boolean signed, java.math.BigInteger value) {
            var magnitude = value.abs().mod(java.math.BigInteger.TEN.pow(digits));
            boolean negative = signed && value.signum() < 0 && magnitude.signum() != 0;
            if (mode.equals("binary")) {
                long raw = (negative ? magnitude.negate() : magnitude).longValue();
                for (int at = offset + width - 1; at >= offset; at--) {
                    data[at] = (byte) raw;
                    raw >>= 8;
                }
                return;
            }
            if (mode.equals("packed")) {
                String sign = negative ? "d" : signed ? "c" : "f";
                byte[] raw = _cobolMemory(_cobolPadDigits(magnitude.toString(), width * 2 - 1) + sign);
                System.arraycopy(raw, 0, data, offset, width);
                return;
            }
            String text = _cobolPadDigits(magnitude.toString(), digits);
            boolean leading = mode.startsWith("leading");
            if (mode.endsWith("separate")) {
                String sign = negative ? "-" : "+";
                text = leading ? sign + text : text + sign;
            }
            byte[] raw = text.getBytes(java.nio.charset.StandardCharsets.US_ASCII);
            if (mode.endsWith("overpunch") && negative) {
                raw[leading ? 0 : raw.length - 1] += 64;
            }
            System.arraycopy(raw, 0, data, offset, width);
        }

        private static String _cobolDisplay(byte[] data, String mode, int digits, int scale, boolean signed) {
            String text;
            boolean negative;
            if (mode.equals("binary") || mode.equals("packed")) {
                var value = _cobolNumber(data, mode, signed);
                negative = value.signum() < 0 || (mode.equals("packed") && signed && (data[data.length - 1] & 15) == 13);
                text = _cobolPadDigits(value.abs().mod(java.math.BigInteger.TEN.pow(digits)).toString(), digits);
            } else {
                var raw = _cobolDisplayDigits(data, mode);
                text = _cobolText(raw.data());
                negative = raw.negative();
            }
            if (scale != 0) {
                int point = text.length() - scale;
                text = text.substring(0, point) + "." + text.substring(point);
            }
            return (signed ? negative ? "-" : "+" : "") + text;
        }

        private static boolean _cobolNumeric(byte[] data, String mode, int digits, boolean signed) {
            if (mode.equals("binary")) {
                return true;
            }
            if (mode.equals("packed")) {
                int sign = data[data.length - 1] & 15;
                if (signed ? sign != 12 && sign != 13 : sign != 15) {
                    return false;
                }
                int padding = data.length * 2 - 1 - digits;
                for (int at = 0; at < data.length * 2 - 1; at++) {
                    int digit = (data[at / 2] >> (at % 2 == 0 ? 4 : 0)) & 15;
                    if (at < padding ? digit != 0 : digit >= 10) {
                        return false;
                    }
                }
                return true;
            }
            if (mode.endsWith("separate")) {
                byte sign = data[mode.startsWith("leading") ? 0 : data.length - 1];
                if (sign != '+' && sign != '-') {
                    return false;
                }
            }
            for (byte digit : _cobolDisplayDigits(data, mode).data()) {
                if (digit < '0' || digit > '9') {
                    return false;
                }
            }
            return true;
        }

        private static void _cobolPrint(String text) {
            System.out.writeBytes(_cobolBytes(text + "\n"));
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

        private record SqlResult(int code, String state, Object[] row) {
        }

        private SqlResult sqlQuery(String sql, Object... params) {
            try {
                Object[] row = jdbcTemplate.queryForObject(sql, (rs, rowNum) -> sqlRow(rs), params);
                return new SqlResult(0, "00000", row);
            } catch (EmptyResultDataAccessException error) {
                return new SqlResult(100, "02000", null);
            } catch (IncorrectResultSizeDataAccessException error) {
                return new SqlResult(-811, "21000", null);
            } catch (DataAccessException error) {
                return sqlFailure(error);
            }
        }

        private SqlResult sqlUpdate(String sql, Object... params) {
            try {
                int count = jdbcTemplate.update(sql, params);
                return count == 0 ? new SqlResult(100, "02000", null) : new SqlResult(0, "00000", null);
            } catch (DataAccessException error) {
                return sqlFailure(error);
            }
        }

        private SqlResult sqlCommand(String sql) {
            try {
                jdbcTemplate.execute(sql);
                return new SqlResult(0, "00000", null);
            } catch (DataAccessException error) {
                return sqlFailure(error);
            }
        }

        private SqlResult sqlFailure(DataAccessException error) {
            logger.error("Error SQL: {}", error.getMessage());
            if (error.getMostSpecificCause() instanceof SQLException cause) {
                int code = cause.getErrorCode() == 0 ? -1 : -Math.abs(cause.getErrorCode());
                return new SqlResult(code, cause.getSQLState() == null ? "HY000" : cause.getSQLState(), null);
            }
            return new SqlResult(-1, "HY000", null);
        }

        private static Object[] sqlRow(ResultSet rs) throws SQLException {
            Object[] row = new Object[rs.getMetaData().getColumnCount()];
            for (int column = 0; column < row.length; column++) {
                row[column] = rs.getObject(column + 1);
            }
            return row;
        }

        private static BigDecimal sqlDecimal(Object value, int scale) {
            BigDecimal number = value == null ? BigDecimal.ZERO : new BigDecimal(value.toString().trim());
            return number.setScale(scale, RoundingMode.DOWN);
        }

        private static int sqlInt(Object value) {
            return sqlDecimal(value, 0).intValue();
        }

        private static long sqlLong(Object value) {
            return sqlDecimal(value, 0).longValue();
        }

        private static String sqlText(Object value, int width) {
            String text = value == null ? "" : value.toString();
            if (width == 0) {
                return text;
            }
            return text.length() >= width ? text.substring(0, width) : text + " ".repeat(width - text.length());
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
    }
}
