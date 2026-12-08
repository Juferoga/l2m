package app.migrated;

import java.math.BigDecimal;
import java.math.MathContext;
import java.util.Locale;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Clases implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Clases.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private Cuenta cuenta;
        private CuentaAhorro ahorro;
        private Nodo primero;
        private Nodo actual;
        private Nodo nuevo;
        private int suma;
        private int i;

        void run(String... args) {
            cuenta = new Cuenta().create("Ana Ruiz", new BigDecimal("1000.50"));
            cuenta.depositar(new BigDecimal("250.25"));
            if (cuenta.retirar(BigDecimal.valueOf(5000))) {
                logger.info("Retiro aprobado");
            } else {
                logger.info("Retiro denegado");
            }
            cuenta.retirar(new BigDecimal("100.10"));
            cuenta.titular = "Ana M. Ruiz";
            cuenta.setTasa(99);
            logger.info("{}", cuenta.resumen());
            logger.info("Movimientos: {}", cuenta.movimientos);
            logger.info("Estado: {}", cuenta.getEstado());
            ahorro = new CuentaAhorro().create("Luis Mora", BigDecimal.valueOf(300), new BigDecimal("800.75"));
            ahorro.depositar(new BigDecimal("99.99"));
            logger.info("{}", ahorro.resumen2());
            logger.info("Faltante: {}", String.format(Locale.ROOT, "%.2f", ahorro.faltante()));
            ahorro.meta = BigDecimal.valueOf(350);
            logger.info("Faltante: {}", String.format(Locale.ROOT, "%.2f", ahorro.faltante()));
            ahorro.depositar(BigDecimal.valueOf(20));
            logger.info("Estado: {} / faltante {}", ahorro.getEstado(), String.format(Locale.ROOT, "%.2f", ahorro.faltante()));
            cuenta = ahorro;
            logger.info("Alias: {}", cuenta.titular);
            primero = new Nodo().create(10);
            actual = primero;
            for (i = 2; i <= 4; i++) {
                nuevo = new Nodo().create(i * 10);
                actual.siguiente = nuevo;
                actual = nuevo;
            }
            suma = 0;
            actual = primero;
            while (actual != null) {
                suma += actual.valor;
                actual = actual.siguiente;
            }
            logger.info("Suma de la lista: {}", suma);
            if (primero.siguiente.siguiente.siguiente.siguiente == null) {
                logger.info("Fin de la lista");
            }
            if (ahorro != null) {
                ahorro.destroy();
            }
        }

        class Cuenta {
            protected String titular = "";
            protected BigDecimal saldo = BigDecimal.ZERO;
            protected int movimientos = 0;
            protected double tasa = 0.0;

            protected final void registrar(String detalle) {
                this.movimientos = this.movimientos + 1;
                logger.info("  [{}] {}", this.movimientos, detalle);
            }

            protected final void setTasa(double valor) {
                if (valor < 0) {
                    this.tasa = 0;
                } else if (valor > 10) {
                    this.tasa = 10;
                } else {
                    this.tasa = valor;
                }
            }

            protected final String getEstado() {
                String result = "";
                if (this.saldo.compareTo(BigDecimal.valueOf(1000)) > 0) {
                    result = "holgada";
                } else if (this.saldo.compareTo(BigDecimal.ZERO) > 0) {
                    result = "ajustada";
                } else {
                    result = "sin fondos";
                }
                return result;
            }

            public Cuenta create(String aTitular, BigDecimal aSaldo) {
                this.titular = aTitular;
                this.saldo = aSaldo;
                this.movimientos = 0;
                this.tasa = 0.5;
                logger.info("Cuenta abierta: {}", this.titular);
                return this;
            }

            public void destroy() {
                logger.info("Cuenta cerrada: {}", this.titular);
            }

            public final void depositar(BigDecimal monto) {
                this.saldo = this.saldo.add(monto);
                this.registrar("deposito " + String.format(Locale.ROOT, "%.2f", monto));
            }

            public final boolean retirar(BigDecimal monto) {
                boolean result = false;
                if (monto.compareTo(this.saldo) > 0) {
                    this.registrar("retiro rechazado " + String.format(Locale.ROOT, "%.2f", monto));
                    result = false;
                    return result;
                }
                this.saldo = this.saldo.subtract(monto);
                this.registrar("retiro " + String.format(Locale.ROOT, "%.2f", monto));
                result = true;
                return result;
            }

            public final String resumen() {
                return this.titular + " saldo=" + String.format(Locale.ROOT, "%.2f", this.saldo) + " tasa=" + formatFloat(this.tasa);
            }
        }

        class CuentaAhorro extends Cuenta {
            protected BigDecimal meta = BigDecimal.ZERO;

            public CuentaAhorro create(String aTitular, BigDecimal aSaldo, BigDecimal aMeta) {
                super.create(aTitular, aSaldo);
                this.meta = aMeta;
                this.setTasa(2.25);
                return this;
            }

            public final String resumen2() {
                return super.resumen() + " meta=" + String.format(Locale.ROOT, "%.2f", this.meta);
            }

            public final BigDecimal faltante() {
                BigDecimal result = BigDecimal.ZERO;
                if (this.saldo.compareTo(this.meta) >= 0) {
                    result = BigDecimal.ZERO;
                } else {
                    result = this.meta.subtract(this.saldo);
                }
                return result;
            }
        }

        class Nodo {
            protected int valor = 0;
            protected Nodo siguiente = null;

            public Nodo create(int aValor) {
                this.valor = aValor;
                this.siguiente = null;
                return this;
            }
        }

        private static String formatFloat(double value) {
            BigDecimal rounded = new BigDecimal(value).round(new MathContext(15));
            return rounded.stripTrailingZeros().toPlainString();
        }
    }
}
