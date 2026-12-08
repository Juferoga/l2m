package app.migrated;

import java.util.Locale;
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

        private String msg = "";
        private int total;
        private String line = "";
        private String name = "";
        private int age;

        void run(String... args) {
            msg = "Total: " + String.valueOf(total) + " items";
            line = String.format(Locale.ROOT, "%s tiene %d años", name, age);
        }
    }
}
