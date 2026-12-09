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

        private int code;

        void run(String... args) {
            if (code == 1) {
                logger.info("Uno");
            } else if (code == 2 || code == 3) {
                logger.info("Dos o tres");
            } else if (code >= 4 && code <= 9) {
                logger.info("Varios");
            } else {
                logger.info("Otro");
            }
        }
    }
}
