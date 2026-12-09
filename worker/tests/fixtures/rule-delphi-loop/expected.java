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

        private int i;
        private int sum;
        private int n;

        void run(String... args) {
            for (i = 1; i <= 10; i++) {
                sum += i;
            }
            while (sum > 0) {
                sum--;
            }
            do {
                n++;
            } while (n < 5);
        }
    }
}
