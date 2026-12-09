package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.Arrays;
import java.util.Locale;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Inventario implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Inventario.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private static final int MAX_ITEMS = 5;
        private static final double TAX_RATE = 0.19;

        private BigDecimal[] prices = new BigDecimal[5];
        private int[] stock = new int[5];
        private int i;
        private int total;
        private BigDecimal amount = BigDecimal.ZERO;
        private String level = "";

        {
            Arrays.fill(prices, BigDecimal.ZERO);
        }

        void run(String... args) {
            for (i = 1; i <= MAX_ITEMS; i++) {
                prices[i - 1] = BigDecimal.valueOf(1250.50 * i).setScale(4, RoundingMode.HALF_UP);
                stock[i - 1] = i * 4;
            }
            total = 0;
            amount = BigDecimal.ZERO;
            i = 1;
            while (i <= MAX_ITEMS) {
                amount = amount.add(itemValue(prices[i - 1], stock[i - 1]));
                total += stock[i - 1];
                i++;
            }
            do {
                i--;
            } while (i > 1);
            level = classify(total);
            logger.info("Unidades: {} ({})", total, level);
            report("Valor inventario", amount);
            if (amount.compareTo(BigDecimal.valueOf(50000)) > 0) {
                logger.info("Inventario alto con impuesto: {}", String.format(Locale.ROOT, "%.2f", amount.multiply(BigDecimal.valueOf(1 + TAX_RATE))));
            } else {
                logger.info("Inventario normal");
            }
        }

        public BigDecimal itemValue(BigDecimal price, int qty) {
            return price.multiply(BigDecimal.valueOf(qty));
        }

        public String classify(int units) {
            String result = "";
            if (units == 0) {
                result = "AGOTADO";
            } else if (units >= 1 && units <= 10) {
                result = "BAJO";
            } else if (units == 11 || units == 12 || units == 13 || units == 14 || units == 15) {
                result = "MEDIO";
            } else {
                result = "ALTO";
            }
            return result;
        }

        public void report(String name, BigDecimal value) {
            logger.info("{}: {}", name, String.format(Locale.ROOT, "%.2f", value));
        }
    }
}
