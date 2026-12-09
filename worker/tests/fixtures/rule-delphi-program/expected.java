package app.migrated;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Hello implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Hello.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        void run(String... args) {
            logger.info("Hola");
        }
    }
}
