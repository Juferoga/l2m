package app.migrated;

import java.math.BigDecimal;
import java.math.MathContext;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Interfaces implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Interfaces.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private ITarifa tarifa;
        private ParInteger montos;
        private ParString nombres;
        private CajaDouble caja;

        void run(String... args) {
            tarifa = new TarifaFija().create(1500);
            logger.info("{}", aplicar(tarifa, 20000));
            tarifa = new TarifaPorcentual().create(19);
            logger.info("{}", aplicar(tarifa, 20000));
            logger.info("{}", tarifa.nombre());
            montos = new ParInteger().create(120, 45);
            logger.info("Par: {} y {}", montos.primero2(), montos.segundo2());
            montos.intercambiar();
            logger.info("Intercambiado: {} y {}", montos.primero2(), montos.segundo2());
            logger.info("Suma: {}", montos.primero2() + montos.segundo2());
            nombres = new ParString().create("ana", "luis");
            nombres.intercambiar();
            logger.info("{} antes que {}", nombres.primero2(), nombres.segundo2());
            caja = new CajaDouble();
            caja.guardar(12.5);
            caja.guardar(caja.sacar() * 2);
            logger.info("Caja: {} en {} usos", formatFloat(caja.sacar()), caja.usos);
        }

        public String aplicar(ITarifa tarifa2, int monto) {
            return tarifa2.nombre() + ": " + String.valueOf(tarifa2.calcular(monto));
        }

        interface ITarifa {

            int calcular(int monto);

            String nombre();
        }

        class TarifaFija implements ITarifa {
            protected int valor = 0;

            @Override
            public String nombre() {
                return "fija";
            }

            public TarifaFija create(int aValor) {
                this.valor = aValor;
                return this;
            }

            @Override
            public int calcular(int monto) {
                return monto + this.valor;
            }
        }

        class TarifaPorcentual implements ITarifa {
            protected int porcentaje = 0;

            public TarifaPorcentual create(int aPorcentaje) {
                this.porcentaje = aPorcentaje;
                return this;
            }

            @Override
            public int calcular(int monto) {
                return monto + monto * this.porcentaje / 100;
            }

            @Override
            public String nombre() {
                return "porcentual " + String.valueOf(this.porcentaje) + "%";
            }
        }

        class ParInteger {
            protected int primero = 0;
            protected int segundo = 0;

            public ParInteger create(int aPrimero, int aSegundo) {
                this.primero = aPrimero;
                this.segundo = aSegundo;
                return this;
            }

            public final int primero2() {
                return this.primero;
            }

            public final int segundo2() {
                return this.segundo;
            }

            public final void intercambiar() {
                int temporal = 0;
                temporal = this.primero;
                this.primero = this.segundo;
                this.segundo = temporal;
            }
        }

        class ParString {
            protected String primero = "";
            protected String segundo = "";

            public ParString create(String aPrimero, String aSegundo) {
                this.primero = aPrimero;
                this.segundo = aSegundo;
                return this;
            }

            public final String primero2() {
                return this.primero;
            }

            public final String segundo2() {
                return this.segundo;
            }

            public final void intercambiar() {
                String temporal = "";
                temporal = this.primero;
                this.primero = this.segundo;
                this.segundo = temporal;
            }
        }

        class CajaDouble {
            protected double valor = 0.0;
            protected int usos = 0;

            public final void guardar(double aValor) {
                this.valor = aValor;
                this.usos = this.usos + 1;
            }

            public final double sacar() {
                return this.valor;
            }
        }

        private static String formatFloat(double value) {
            BigDecimal rounded = new BigDecimal(value).round(new MathContext(15));
            return rounded.stripTrailingZeros().toPlainString();
        }
    }
}
