package app.migrated;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class LegacyProgram implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(LegacyProgram.class);

    private int total;

    @Override
    public void run(String... args) {
        if (total > 100) {
            logger.info("Alto");
        } else {
            logger.info("Bajo");
            total = 0;
        }
    }
}
