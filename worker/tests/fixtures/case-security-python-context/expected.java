package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Lc implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Lc.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private int localcontext = 5;
        private int decDiv = 5;
        private BigDecimal wsAmt = new BigDecimal("10.25");
        private BigDecimal wsT = BigDecimal.ZERO;

        void run(String... args) {
            mainPara();
        }

        private void mainPara() {
            wsT = fitPic(wsAmt.divide(BigDecimal.valueOf(7), 40, RoundingMode.DOWN).setScale(2, RoundingMode.HALF_UP), 7, false);
            logger.info("{}{}{}", fmtPic(wsT, 7, 2, false), fmtPic(BigDecimal.valueOf(localcontext), 4, 0, false), fmtPic(BigDecimal.valueOf(decDiv), 4, 0, false));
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
