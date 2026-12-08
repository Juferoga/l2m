package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Grande implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Grande.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        // TODO(legacy2modern): COBOL-UNKNOWN (linea 6) 01 WS-ENORME PIC X(70000).
        // TODO(legacy2modern): COBOL-OCCURS (linea 8) 05 WS-FILA PIC 9(4) OCCURS 999999999.

        private String wsLargo = "ABC                                                                                                 ";
        private int[] wsItem = new int[10];

        void run(String... args) {
            mainPara();
        }

        private void mainPara() {
            // TODO(legacy2modern): COBOL-UNKNOWN (linea 13) MOVE "XYZ" TO WS-ENORME
            // TODO(legacy2modern): COBOL-OCCURS (linea 14) MOVE 1 TO WS-FILA ( 1 )
            wsItem[0] = 2;
            logger.info("[{}]", wsLargo);
            logger.info("{}", fmtPic(BigDecimal.valueOf(wsItem[0]), 4, 0, false));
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
