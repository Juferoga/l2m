package app.migrated;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class LegacyProgram implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(LegacyProgram.class);

    private int wsError;

    @Override
    public void run(String... args) {
        if (wsError > 0) {
            logger.info("ERROR");
            return;
        }
        logger.info("OK");
    }
}
