package app.migrated;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.stereotype.Service;

@Service
public class Utilidades {

    private static final Logger logger = LoggerFactory.getLogger(Utilidades.class);

    public int clamp(int value, int low, int high) {
        return new Execution().clamp(value, low, high);
    }

    public void show(int color) {
        new Execution().show(color);
    }

    public void initialize() {
        new Execution().initialize();
    }

    private final class Execution {

        private static final int ROJO = 0;
        private static final int VERDE = 1;
        private static final int AZUL = 2;

        private int calls = 0;

        public int clamp(int value, int low, int high) {
            int result = 0;
            calls++;
            if (value < low) {
                result = low;
            } else if (value > high) {
                result = high;
            } else {
                result = value;
            }
            return result;
        }

        public void show(int color) {
            if (color == ROJO) {
                logger.info("rojo");
            } else if (color == VERDE) {
                logger.info("verde");
            } else {
                logger.info("otro");
            }
        }

        private int helper() {
            return calls * 2;
        }

        public void initialize() {
            calls = 0;
        }
    }
}
