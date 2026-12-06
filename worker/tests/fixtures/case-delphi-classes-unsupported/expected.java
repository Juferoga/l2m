package app.migrated;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class FueraDeAlcance implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(FueraDeAlcance.class);

    // TODO(legacy2modern): DELPHI-CLASS IFigura = interface function Area : Integer; end;
    // TODO(legacy2modern): DELPHI-UNKNOWN procedure TContador.Sumar(N : Integer);
    // TODO(legacy2modern): DELPHI-UNKNOWN procedure TContador.Sumar(N, M : Integer);
    // TODO(legacy2modern): DELPHI-CLASS class function TContador.Nuevo : TContador;

    private Contador c;

    @Override
    public void run(String... args) {
        c = new Contador().create(10);
        // TODO(legacy2modern): DELPHI-UNKNOWN C.Sumar(5)
        logger.info("{}", c.valor2());
    }

    class Contador {
        protected int valor = 0;

        public Contador create(int inicial) {
            this.valor = inicial;
            return this;
        }

        public final int valor2() {
            return this.valor;
        }
    }
}
