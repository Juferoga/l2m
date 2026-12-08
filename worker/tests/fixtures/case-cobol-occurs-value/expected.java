package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.Arrays;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Semana implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Semana.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private int wsI = 0;
        private int wsPendientes = 0;
        private String[] wsEstado = new String[7];
        private String[] wsCodigo = new String[7];
        private int[] wsCant = new int[7];
        private BigDecimal[] wsPrecio = new BigDecimal[7];
        private int[] wsNota = new int[7];
        private int[] wsDigito = new int[5];

        {
            Arrays.fill(wsEstado, "P");
            Arrays.fill(wsCodigo, "AB  ");
            Arrays.fill(wsCant, 5);
            Arrays.fill(wsPrecio, new BigDecimal("-1.25"));
            Arrays.fill(wsDigito, 3);
        }

        void run(String... args) {
            for (wsI = 1; wsI <= 7; wsI++) {
                if ("P".equals(wsEstado[wsI - 1])) {
                    wsPendientes = (int) fitInt(wsPendientes + 1, 1, false);
                }
            }
            logger.info("{} {}{}", fmtPic(BigDecimal.valueOf(wsPendientes), 1, 0, false), wsCodigo[0], fmtPic(BigDecimal.valueOf(wsCant[1]), 3, 0, false));
            logger.info("{} {} {}", fmtPic(wsPrecio[2], 3, 2, true), fmtPic(BigDecimal.valueOf(wsNota[3]), 2, 0, false), fmtPic(BigDecimal.valueOf(wsDigito[4]), 1, 0, false));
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
