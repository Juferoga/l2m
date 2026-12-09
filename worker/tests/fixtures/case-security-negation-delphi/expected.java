package app.migrated;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Neg implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Neg.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private int a;
        private int b;
        private double x;
        private double y;

        void run(String... args) {
            b = 10;
            y = 3.0;
            a = -(-b);
            x = -(-y);
            a -= -b;
            logger.info("{} {}", a, b);
            if (x == y) {
                logger.info("X OK");
            }
        }
    }
}
