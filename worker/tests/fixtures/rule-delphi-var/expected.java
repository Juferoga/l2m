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

        private static final int MAX_ITEMS = 10;

        private int count;
        private BigDecimal price = BigDecimal.ZERO;
        private String name = "";
        private boolean active;

        void run(String... args) {
        }
    }
}
