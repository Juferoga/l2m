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

        private int wsCode;

        void run(String... args) {
            if (wsCode == 1) {
                logger.info("ALTA");
            } else if (wsCode >= 2 && wsCode <= 4) {
                logger.info("MEDIA");
            } else {
                logger.info("BAJA");
            }
        }
    }
}
