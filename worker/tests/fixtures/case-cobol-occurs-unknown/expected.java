package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.Locale;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Tablas implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Tablas.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        // TODO(legacy2modern): COBOL-OCCURS (linea 8) 10 WS-CELL PIC 9(4) OCCURS 4 TIMES.

        private int wsN = 3;
        private int[] wsValue = new int[10];
        private String wsText = "ABC       ";
        private String wsOut = "                    ";
        private String l2mTexto = "";
        private int l2mPosicion = 0;
        private int l2mLargo = 0;

        void run(String... args) {
            // TODO(legacy2modern): COBOL-OCCURS (linea 14) MOVE 1 TO WS-CELL ( 1 2 )
            wsValue[1] = 7;
            wsText = String.format(Locale.ROOT, "%-10.10s", acceptLine());
            l2mTexto = "";
            l2mPosicion = wsText.indexOf(" ") + 1;
            if (l2mPosicion > 0) {
                l2mTexto += wsText.substring(0, l2mPosicion - 1);
            } else {
                l2mTexto += wsText;
            }
            l2mLargo = l2mTexto.length();
            if (l2mLargo > 20) {
                l2mLargo = 20;
            }
            wsOut = l2mTexto.substring(0, l2mLargo) + wsOut.substring(l2mLargo, l2mLargo + (20 - l2mLargo));
            wsOut = String.format(Locale.ROOT, "%-20.20s", wsText.substring(0, 2));
            logger.info("{} {}", wsText.toUpperCase(), fmtPic(BigDecimal.valueOf(wsValue[1]), 4, 0, false));
        }

        private static String acceptLine() {
            var bytes = new java.io.ByteArrayOutputStream();
            try {
                for (int ch; (ch = System.in.read()) != -1 && ch != '\n'; ) {
                    bytes.write(ch);
                }
            } catch (java.io.IOException error) {
                throw new java.io.UncheckedIOException(error);
            }
            String line = bytes.toString(java.nio.charset.StandardCharsets.UTF_8);
            return line.endsWith("\r") ? line.substring(0, line.length() - 1) : line;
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
