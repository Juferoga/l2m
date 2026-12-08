package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Hostil implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Hostil.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private String wsA = "a\\\\u000a`${x}{}%s'\u202e\u2066z         ";
        private int wsN = 5;

        void run(String... args) {
            logger.info("{}{}", "HOLA {} ", fmtPic(BigDecimal.valueOf(wsN), 3, 0, false));
            logger.info("{}{}{}{}", "q\\\\u000a`${x}{y}%s'\u2028\001", fmtPic(BigDecimal.valueOf(wsN), 3, 0, false), " ", wsA);
            logger.info("{}{}", "fin\\", fmtPic(BigDecimal.valueOf(wsN), 3, 0, false));
            // TODO(legacy2modern): COBOL-EXEC-SQL (linea 11) EXEC SQL SELECT "/u000aSystem.out.println("PWNED");//" END-EXEC
            // TODO(legacy2modern): COBOL-EXEC-SQL (linea 12) EXEC SQL SELECT "* / ? /u000d PWNED" END-EXEC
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
