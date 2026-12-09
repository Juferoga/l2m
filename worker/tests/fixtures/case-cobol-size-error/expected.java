package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Trunca implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Trunca.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private int a = 999;
        private int b = 0;
        private BigDecimal c = BigDecimal.ZERO;
        private BigDecimal d = BigDecimal.ZERO;
        private int n = 12345;

        void run(String... args) {
            a = (int) fitInt(a + 1, 3, false);
            logger.info("A {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
            a = (int) fitInt(1005, 3, false);
            logger.info("A {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
            a = (int) fitInt(-7, 3, false);
            logger.info("A {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
            b = (int) fitInt(-1234, 3, true);
            logger.info("B {}", fmtPic(BigDecimal.valueOf(b), 3, 0, true));
            c = fitPic(new BigDecimal("12345.678").setScale(2, RoundingMode.DOWN), 3, false);
            logger.info("C {}", fmtPic(c, 3, 2, false));
            c = fitPic(new BigDecimal("12345.678").setScale(2, RoundingMode.HALF_UP), 3, false);
            logger.info("C {}", fmtPic(c, 3, 2, false));
            d = fitPic(BigDecimal.ZERO.subtract(new BigDecimal("99999.995")).setScale(2, RoundingMode.HALF_UP), 3, true);
            logger.info("D {}", fmtPic(d, 3, 2, true));
            a = (int) fitInt(n, 3, false);
            logger.info("A {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
            a = (int) fitInt(-5, 3, false);
            logger.info("A {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
            a = 7;
            if (1000 + a < 1000 && 1000 + a > -1000) {
                a = (int) fitInt(1000 + a, 3, false);
                logger.info("OK {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
            } else {
                logger.info("SIZE ERROR {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
            }
            if (1 + a < 1000 && 1 + a > -1000) {
                a = (int) fitInt(1 + a, 3, false);
                logger.info("OK {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
            } else {
                logger.info("SIZE ERROR {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
            }
            if (a + 995 < 1000 && a + 995 > -1000) {
                a = (int) fitInt(a + 995, 3, false);
            } else {
                logger.info("SIZE ERROR {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
            }
            if (new BigDecimal("999.995").compareTo(new BigDecimal("999.995")) < 0 && new BigDecimal("999.995").compareTo(new BigDecimal("999.995").negate()) > 0) {
                c = fitPic(new BigDecimal("999.995").setScale(2, RoundingMode.HALF_UP), 3, false);
            } else {
                logger.info("SIZE ERROR C {}", fmtPic(c, 3, 2, false));
            }
            if (new BigDecimal("999.995").compareTo(BigDecimal.valueOf(1000)) < 0 && new BigDecimal("999.995").compareTo(BigDecimal.valueOf(-1000)) > 0) {
                c = fitPic(new BigDecimal("999.995").setScale(2, RoundingMode.DOWN), 3, false);
                logger.info("OK C {}", fmtPic(c, 3, 2, false));
            } else {
                logger.info("SIZE ERROR C {}", fmtPic(c, 3, 2, false));
            }
            if (-5 < 1000 && -5 > -1000) {
                a = (int) fitInt(-5, 3, false);
                logger.info("OK NEG {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
            } else {
                logger.info("SIZE ERROR NEG {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
            }
            logger.info("DIV0 {}", fmtPic(BigDecimal.valueOf(a), 3, 0, false));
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
    }
}
