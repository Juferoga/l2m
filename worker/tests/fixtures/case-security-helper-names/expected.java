package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Coll implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Coll.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private int roundDiv = 5;
        private int fmtPicValue = 6;
        private int fitPicValue = 6;
        private int formatScaled = 6;
        private int roundHalfEven = 6;
        private int scaleFloat = 6;
        private int decAdd = 6;
        private int pow10 = 6;
        private int big = 6;
        private int strconv = 6;
        private int strings = 6;
        private int self = 6;
        private int locale = 6;
        private int decimal = 6;
        private int roundHalfEvenX = 6;
        private BigDecimal wsAmt = new BigDecimal("10.25");
        private String wsEd = "";
        private BigDecimal wsT = BigDecimal.ZERO;

        void run(String... args) {
            mainPara();
        }

        private String editarWsEd(BigDecimal valor) {
            String digitos = "";
            String result = "";
            digitos = fmtPic(valor, 4, 2, false);
            result = "";
            if ("0".equals(digitos.substring(0, 1))) {
                result += " ";
            } else {
                result += digitos.substring(0, 1);
            }
            if ("0".equals(digitos.substring(0, 1))) {
                result += " ";
            } else {
                result += ",";
            }
            if ("00".equals(digitos.substring(0, 2))) {
                result += " ";
            } else {
                result += digitos.substring(1, 2);
            }
            if ("000".equals(digitos.substring(0, 3))) {
                result += " ";
            } else {
                result += digitos.substring(2, 3);
            }
            result += digitos.substring(3, 4);
            result += ".";
            result += digitos.substring(5, 6);
            result += digitos.substring(6, 7);
            return result;
        }

        private void mainPara() {
            wsT = fitPic(wsAmt.divide(BigDecimal.valueOf(3), 40, RoundingMode.DOWN).setScale(2, RoundingMode.HALF_UP), 7, false);
            wsT = fitPic(wsAmt.divide(BigDecimal.valueOf(7), 40, RoundingMode.DOWN).setScale(2, RoundingMode.HALF_UP), 7, false);
            wsEd = editarWsEd(wsAmt);
            roundDiv = (int) fitInt(roundDiv + fmtPicValue + fitPicValue + big + formatScaled + scaleFloat + decAdd + pow10 + strconv + strings + self + locale + decimal + roundHalfEven, 4, false);
            logger.info("{} {} {}", wsEd, fmtPic(wsT, 7, 2, false), fmtPic(BigDecimal.valueOf(roundDiv), 4, 0, false));
            roundDivP();
            fmtPicP();
        }

        private void roundDivP() {
            logger.info("P1");
        }

        private void fmtPicP() {
            logger.info("P2");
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
