package app.migrated;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class LegacyProgram implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(LegacyProgram.class);

    private int wsTotal;

    @Override
    public void run(String... args) {
        mainPara();
    }

    private void mainPara() {
        initPara();
    }

    private void initPara() {
        wsTotal = 0;
    }
}
