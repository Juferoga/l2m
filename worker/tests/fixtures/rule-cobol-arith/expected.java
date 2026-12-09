package app.migrated;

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

        private int wsCount;
        private int wsTotal;
        private int wsPrice;
        private int wsQty;
        private int wsHalf;

        void run(String... args) {
            wsCount++;
            wsTotal = wsPrice * wsQty;
            wsHalf = wsTotal / 2;
        }
    }
}
