package app.migrated;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class FueraDeAlcance implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(FueraDeAlcance.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private Contador c;

        void run(String... args) {
            c = new Contador().create(10);
            c.sumar(5);
            logger.info("{}", c.valor2());
        }

        private Contador contadorNuevo() {
            return new Contador().create(0);
        }

        interface IFigura {

            int area();
        }

        class Contador {
            protected int valor = 0;

            public Contador create(int inicial) {
                this.valor = inicial;
                return this;
            }

            public final void sumar(int n) {
                this.valor = this.valor + n;
            }

            public final void sumar2(int n, int m) {
                this.valor = this.valor + n + m;
            }

            public final int valor2() {
                return this.valor;
            }
        }
    }
}
