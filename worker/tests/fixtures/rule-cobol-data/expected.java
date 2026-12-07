package app.migrated;

import java.math.BigDecimal;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class LegacyProgram implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(LegacyProgram.class);

    private int wsCount = 0;
    private BigDecimal wsRate = new BigDecimal("0.015");
    private String wsName = "SIN NOMBRE                    ";
    private String wsFlag = "N";

    @Override
    public void run(String... args) {
    }
}
