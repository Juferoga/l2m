package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.time.ZonedDateTime;
import java.time.format.DateTimeFormatter;
import java.util.Locale;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Funciones implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Funciones.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private String wsNombre = "  ana ruiz  ";
        private String wsTexto = "            ";
        private int wsA = -17;
        private int wsResto;
        private String wsFecha = "        ";

        void run(String... args) {
            wsTexto = String.format(Locale.ROOT, "%-12.12s", wsNombre.trim().toUpperCase());
            wsResto = (int) fitInt((wsA % 5 + 5) % 5, 4, true);
            wsFecha = String.format(Locale.ROOT, "%-8.8s", ZonedDateTime.now().format(DateTimeFormatter.ofPattern("yyyyMMddHHmmssSSxx")).substring(0, 8));
            logger.info("{} {}", wsTexto, fmtPic(BigDecimal.valueOf(wsResto), 4, 0, true));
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
