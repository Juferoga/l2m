package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Neg implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Neg.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private int wsA = 0;
        private int wsB = 10;
        private double wsC;
        private double wsD = 3;

        void run(String... args) {
            mainPara();
        }

        private void mainPara() {
            wsA = -(-wsB);
            wsA = -(-wsB);
            wsC = -(-wsD);
            logger.info("{} {}", fmtPic(BigDecimal.valueOf(wsA), 4, 0, true), fmtPic(BigDecimal.valueOf(wsB), 4, 0, true));
            if (wsC == wsD) {
                logger.info("C OK");
            }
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
