package app.migrated;

import java.math.BigDecimal;
import java.math.MathContext;
import java.util.Locale;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Misc implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Misc.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private String s = "";
        private String t = "";
        private int n;
        private int k;
        private double x;
        private boolean ok;
        private String c = "";
        private DelphiException e;

        void run(String... args) {
            s = "Hola";
            t = s.toUpperCase() + " " + s.substring(1, 4);
            n = t.length();
            k = t.indexOf("LA") + 1;
            x = (double) n / 4;
            ok = n % 2 == 0 && k != 0;
            c = s.substring(0, 1);
            logger.info("{} {} {} {}", s, n, String.format(Locale.ROOT, "%.3f", x), String.valueOf(ok).toUpperCase());
            if (c.compareTo("A") >= 0 && c.compareTo("Z") <= 0 || "h".equals(c)) {
                logger.info("Mayuscula");
            }
            for (n = 10; n >= 1; n--) {
                if (n == 5) {
                    continue;
                }
                if (n == 2) {
                    break;
                }
                logger.info("{}", n);
            }
            k = Integer.parseInt("42".trim()) / 5;
            logger.info("{} {}", fact(5), formatFloat(Math.sqrt(16.0)));
            logger.info("{} de {}: {}", k, s, String.format(Locale.ROOT, "%.2f", x));
            swap(n, k);
            switch (sign(-3)) {
                case -1 -> logger.info("neg");
                case 0 -> logger.info("cero");
                case 1 -> logger.info("pos");
            }
            try {
                k = k / n;
            } catch (DelphiException caught) {
                e = caught;
                logger.info("Error");
            }
            try {
                logger.info("cuerpo");
            } finally {
                logger.info("fin");
            }
            // TODO(legacy2modern): DELPHI-GOTO goto Fin
        }

        public void swap(int a, int b) {
            int tmp = 0;
            tmp = a;
            a = b;
            b = tmp;
        }

        public long fact(int n2) {
            long result = 0;
            if (n2 <= 1) {
                result = 1;
            } else {
                result = n2 * fact(n2 - 1);
            }
            return result;
        }

        public int sign(int v) {
            int result = 0;
            result = 0;
            if (v > 0) {
                return 1;
            }
            if (v < 0) {
                result = -1;
                return result;
            }
            return result;
        }

        class DelphiException extends RuntimeException {
            public String message = "";

            public DelphiException create(String msg) {
                this.message = msg;
                return this;
            }
        }

        private static String formatFloat(double value) {
            BigDecimal rounded = new BigDecimal(value).round(new MathContext(15));
            return rounded.stripTrailingZeros().toPlainString();
        }
    }
}
