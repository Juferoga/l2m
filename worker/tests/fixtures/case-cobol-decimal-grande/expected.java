package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Grandes implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Grandes.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private BigDecimal wsCapital = new BigDecimal("987654321012345.67");
        private BigDecimal wsTasa = new BigDecimal("0.123457");
        private BigDecimal wsInteres = BigDecimal.ZERO;
        private BigDecimal wsInteresT = BigDecimal.ZERO;
        private BigDecimal wsCuota = BigDecimal.ZERO;
        private BigDecimal wsParte = BigDecimal.ZERO;
        private BigDecimal wsFactor = new BigDecimal("1.07");
        private BigDecimal wsSaldo = BigDecimal.ZERO;
        private BigDecimal wsTotal = BigDecimal.ZERO;

        void run(String... args) {
            wsInteres = fitPic(wsCapital.multiply(wsTasa).setScale(2, RoundingMode.HALF_UP), 15, false);
            logger.info("INTERES: {}", fmtPic(wsInteres, 15, 2, false));
            wsInteresT = fitPic(wsCapital.multiply(wsTasa).setScale(2, RoundingMode.DOWN), 15, false);
            logger.info("INTERES TRUNCADO: {}", fmtPic(wsInteresT, 15, 2, false));
            wsCuota = fitPic(wsCapital.divide(BigDecimal.valueOf(7), 40, RoundingMode.DOWN).divide(BigDecimal.valueOf(3), 78, RoundingMode.DOWN).divide(BigDecimal.valueOf(11), 116, RoundingMode.DOWN).setScale(4, RoundingMode.HALF_UP), 13, false);
            logger.info("CUOTA: {}", fmtPic(wsCuota, 13, 4, false));
            wsCuota = fitPic(wsCapital.divide(wsFactor, 38, RoundingMode.DOWN).divide(BigDecimal.valueOf(12), 76, RoundingMode.DOWN).setScale(4, RoundingMode.DOWN), 13, false);
            logger.info("CUOTA TRUNCADA: {}", fmtPic(wsCuota, 13, 4, false));
            wsParte = fitPic(wsCapital.divide(BigDecimal.valueOf(3), 40, RoundingMode.DOWN).multiply(BigDecimal.valueOf(7)).divide(BigDecimal.valueOf(11), 78, RoundingMode.DOWN).setScale(4, RoundingMode.HALF_UP), 13, false);
            logger.info("PARTE: {}", fmtPic(wsParte, 13, 4, false));
            wsParte = fitPic(wsInteres.divide(new BigDecimal("0.9"), 39, RoundingMode.DOWN).divide(new BigDecimal("1.5"), 76, RoundingMode.DOWN).divide(BigDecimal.valueOf(360), 114, RoundingMode.DOWN).setScale(4, RoundingMode.DOWN), 13, false);
            logger.info("PARTE DIARIA: {}", fmtPic(wsParte, 13, 4, false));
            wsSaldo = wsInteres.subtract(wsCapital);
            logger.info("SALDO: {}", fmtPic(wsSaldo, 15, 2, true));
            wsTotal = fitPic(wsCapital.multiply(wsTasa).multiply(wsFactor).add(wsCapital).setScale(2, RoundingMode.HALF_UP), 16, false);
            logger.info("TOTAL: {}", fmtPic(wsTotal, 16, 2, false));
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
    }
}
