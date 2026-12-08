package app.migrated;

import java.math.BigDecimal;
import java.math.BigInteger;
import java.math.RoundingMode;
import java.util.Locale;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class NumvalExacto implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(NumvalExacto.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private String wsPrecioTxt = "  1234.56CR ";
        private BigDecimal wsPrecio = BigDecimal.ZERO;
        private BigDecimal wsRedondo = BigDecimal.ZERO;
        private int wsCantidad = 0;
        private int wsRechazos = 0;

        void run(String... args) {
            if (testNumval(wsPrecioTxt) != 0) {
                wsRechazos = (int) fitInt(wsRechazos + 1, 4, false);
            } else {
                wsPrecio = fitPic(numval(wsPrecioTxt).setScale(2, RoundingMode.DOWN), 7, true);
                wsRedondo = fitPic(numval(wsPrecioTxt).multiply(BigDecimal.valueOf(2)).setScale(1, RoundingMode.HALF_UP), 7, true);
                wsCantidad = (int) fitInt(numval(" 42 ").longValue(), 4, false);
            }
            logger.info("{} {} {}", fmtPic(wsPrecio, 7, 2, true), fmtPic(wsRedondo, 7, 1, true), fmtPic(BigDecimal.valueOf(wsCantidad), 4, 0, false));
            logger.info("RECHAZOS {}", fmtPic(BigDecimal.valueOf(wsRechazos), 4, 0, false));
        }

        private static BigDecimal fitPic(BigDecimal value, int digits, boolean signed) {
            BigDecimal kept = value.remainder(BigDecimal.TEN.pow(digits));
            return signed ? kept : kept.abs();
        }

        private static long fitInt(long value, int digits, boolean signed) {
            long kept = value % (long) Math.pow(10, digits);
            return signed ? kept : Math.abs(kept);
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

        private static BigDecimal numval(String text) {
            int end = text.length();
            while (end > 0 && (text.charAt(end - 1) == ' ' || text.charAt(end - 1) == '\0')) {
                end--;
            }
            StringBuilder digits = new StringBuilder();
            int decimals = 0;
            boolean point = false;
            int sign = 0;
            for (int i = 0; i < end; i++) {
                char ch = text.charAt(i);
                if (i + 1 < end) {
                    String pair = text.substring(i, i + 2).toUpperCase(Locale.ROOT);
                    if (pair.equals("CR") || pair.equals("DB")) {
                        sign = -1;
                        break;
                    }
                }
                if (ch >= '0' && ch <= '9') {
                    if (ch == '0' && digits.length() == 0 && !point) {
                        continue;
                    }
                    digits.append(ch);
                    if (point) {
                        decimals++;
                    }
                } else if ((ch == '+' || ch == '-') && sign == 0) {
                    sign = ch == '-' ? -1 : 1;
                } else if (ch == '.') {
                    point = true;
                }
            }
            if (digits.length() == 0) {
                return BigDecimal.ZERO;
            }
            BigDecimal value = new BigDecimal(new BigInteger(digits.toString()), decimals);
            return sign < 0 ? value.negate() : value;
        }

        private static int testNumval(String text) {
            int size = text.length();
            if (size == 0) {
                return 1;
            }
            int n = 0;
            boolean sign = false;
            for (; n < size; n++) {
                char ch = text.charAt(n);
                if (isDigit(ch) || ch == '.') {
                    break;
                }
                if (ch == '+' || ch == '-') {
                    if (sign) {
                        return n + 1;
                    }
                    sign = true;
                } else if (ch != ' ') {
                    return n + 1;
                }
            }
            if (n == size) {
                return size + 1;
            }
            int digits = 0;
            boolean point = false;
            boolean space = false;
            scan:
            for (; n < size; n++) {
                char ch = text.charAt(n);
                switch (ch) {
                    case '0', '1', '2', '3', '4', '5', '6', '7', '8', '9' -> {
                        digits++;
                        if (digits > 38 || space) {
                            return n + 1;
                        }
                    }
                    case '.' -> {
                        if (point || space) {
                            return n + 1;
                        }
                        point = true;
                        if (digits > 0 && !isDigit(text.charAt(n - 1))) {
                            return n + 1;
                        }
                        if (digits == 0 && n < size - 1 && !isDigit(text.charAt(n + 1))) {
                            return n + 2;
                        }
                    }
                    case ' ' -> space = true;
                    case '+', '-' -> {
                        if (sign) {
                            return n + 1;
                        }
                        n++;
                        break scan;
                    }
                    case 'C', 'D' -> {
                        if (sign) {
                            return n + 1;
                        }
                        if (n < size - 1 && text.charAt(n + 1) == (ch == 'C' ? 'R' : 'B')) {
                            n += 2;
                            break scan;
                        }
                        return n + 2;
                    }
                    default -> {
                        return n + 1;
                    }
                }
            }
            if (digits == 0) {
                return size + 1;
            }
            for (; n < size; n++) {
                if (text.charAt(n) != ' ') {
                    return n + 1;
                }
            }
            return 0;
        }

        private static boolean isDigit(char ch) {
            return ch >= '0' && ch <= '9';
        }
    }
}
