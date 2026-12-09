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

        private int wsI;
        private int wsSum;

        void run(String... args) {
            for (wsI = 1; wsI <= 10; wsI++) {
                wsSum += wsI;
            }
            for (int i = 0; i < 3; i++) {
                showSum();
            }
        }

        private void showSum() {
            logger.info("{}", wsSum);
        }
    }
}
