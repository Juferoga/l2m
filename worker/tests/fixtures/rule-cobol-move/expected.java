package app.migrated;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class LegacyProgram implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(LegacyProgram.class);

    private int wsTotal;
    private int wsCount;
    private String wsStatus = "";

    @Override
    public void run(String... args) {
        wsTotal = 0;
        wsCount = 0;
        wsStatus = "ACTIVO";
    }
}
