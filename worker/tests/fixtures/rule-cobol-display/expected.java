package app.migrated;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class LegacyProgram implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(LegacyProgram.class);

    private String wsName = "";
    private String wsBalance = "";

    @Override
    public void run(String... args) {
        logger.info("CLIENTE: {} SALDO: {}", wsName, wsBalance);
    }
}
