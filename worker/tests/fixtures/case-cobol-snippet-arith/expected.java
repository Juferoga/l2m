package app.migrated;

import java.math.BigDecimal;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class LegacyProgram implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(LegacyProgram.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private BigDecimal wsTotalAmount = BigDecimal.ZERO;
        private int wsPrice;
        private int wsQty;

        void run(String... args) {
            wsTotalAmount = BigDecimal.valueOf(wsPrice * wsQty);
            if (wsTotalAmount.compareTo(new BigDecimal("1000.50")) > 0) {
                logger.info("DESCUENTO");
                wsTotalAmount = wsTotalAmount.subtract(BigDecimal.valueOf(50));
            }
            logger.info("TOTAL: {}", wsTotalAmount);
        }
    }
}
