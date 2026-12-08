package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Verbos implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Verbos.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private int wsA = 10;
        private int wsB = 3;
        private int wsQ;
        private int wsR;
        private BigDecimal wsAvg = BigDecimal.ZERO;
        private String wsName = "                    ";
        private String wsFlag = "N";
        private int[] wsItem = new int[5];
        private int wsI;
        private int wsCount = 0;
        private String wsCode = "B1";

        void run(String... args) {
            flujo(0, 2);
        }

        private int mainPara() {
            wsQ = (int) fitInt(wsA / wsB, 5, false);
            wsR = (int) fitInt(Math.subtractExact((long) wsA, Math.multiplyExact((long) wsQ, (long) wsB)), 5, false);
            wsAvg = fitPic(BigDecimal.valueOf(wsA).divide(BigDecimal.valueOf(wsB), 38, RoundingMode.DOWN).setScale(2, RoundingMode.HALF_UP), 5, false);
            wsA = (int) fitInt(wsA * 2, 5, true);
            wsCount = (int) fitInt(wsCount + 3, 3, false);
            wsCount = (int) fitInt(wsCount - 1, 3, false);
            wsAvg = fitPic(BigDecimal.valueOf(wsA + wsB).divide(BigDecimal.valueOf(2), 38, RoundingMode.DOWN).setScale(2, RoundingMode.DOWN), 5, false);
            wsName = "ANA                 ";
            wsFlag = "Y";
            if ("Y".equals(wsFlag) && wsA > 5 || wsB == 3) {
                logger.info("SI {}", wsName);
            }
            if (wsA != 0 && !"N".equals(wsFlag)) {
                logger.info("A={}", fmtPic(BigDecimal.valueOf(wsA), 5, 0, true));
            }
            for (wsI = 1; wsI <= 5; wsI++) {
                wsItem[wsI - 1] = wsI;
                wsCount = (int) fitInt(wsCount + wsItem[wsI - 1], 3, false);
            }
            for (int i = 0; i < 3; i++) {
                logger.info("VUELTA");
            }
            while (wsCount >= 10) {
                wsCount = (int) fitInt(wsCount - 10, 3, false);
            }
            if (wsA > 100) {
                logger.info("GRANDE");
            } else if (wsA > 10 && wsB < 5) {
                logger.info("MEDIO");
            } else {
                logger.info("PEQUENO");
            }
            switch (wsCode) {
                case "A1", "B1" -> logger.info("CODIGO AB");
            }
            if (wsName.matches("\\d+")) {
                logger.info("NUMERICO");
            }
            wsName = "                    ";
            wsCount = 0;
            flujo(1, 2);
            logger.info("FIN {}", fmtPic(BigDecimal.valueOf(wsCount), 3, 0, false));
            return -2;
        }

        private int subPara() {
            if (wsCount > 0) {
                return 2;
            }
            logger.info("SUB");
            return -1;
        }

        private int subExit() {
            return -1;
        }

        private void flujo(int inicio, int fin) {
            int actual = 0;
            int siguiente = 0;
            actual = inicio;
            while (actual >= 0) {
                siguiente = -1;
                switch (actual) {
                    case 0 -> siguiente = mainPara();
                    case 1 -> siguiente = subPara();
                    case 2 -> siguiente = subExit();
                }
                if (siguiente == -2) {
                    return;
                } else if (siguiente >= 0) {
                    actual = siguiente;
                } else if (actual == fin || actual >= 2) {
                    return;
                } else {
                    actual++;
                }
            }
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
