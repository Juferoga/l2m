package app.migrated;

import java.util.Locale;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Polimorfismo implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Polimorfismo.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private static final double PI3 = 3.14;

        private Figura[] figuras = new Figura[4];
        private Operacion[] operaciones = new Operacion[2];
        private double total;
        private int i;

        void run(String... args) {
            figuras[0] = new Rectangulo().create(3, 4.5);
            figuras[1] = new Cuadrado().create(2);
            figuras[2] = new Circulo().create(5);
            figuras[3] = new Figura().create("Generica");
            total = 0;
            for (i = 1; i <= 3; i++) {
                mostrar(figuras[i - 1]);
                total += figuras[i - 1].area();
            }
            logger.info("Area total: {}", String.format(Locale.ROOT, "%.2f", total));
            for (i = 1; i <= 3; i++) {
                figuras[i - 1].escalar(2);
            }
            logger.info("Despues de escalar");
            for (i = 1; i <= 4; i++) {
                logger.info("{}", figuras[i - 1].describir());
            }
            logger.info("Escala del circulo: {}", figuras[3 - 1].escala);
            for (i = 1; i <= 4; i++) {
                if (figuras[i - 1] != null) {
                    figuras[i - 1].destroy();
                }
            }
            operaciones[0] = new Suma();
            operaciones[1] = new Resta();
            for (i = 1; i <= 2; i++) {
                logger.info("{}", operaciones[i - 1].informe(10, 4));
            }
        }

        public void mostrar(Figura f) {
            logger.info("{}", f.linea());
        }

        class Figura {
            protected String nombre = "";
            protected int escala = 0;

            public Figura create(String aNombre) {
                this.nombre = aNombre;
                this.escala = 1;
                return this;
            }

            public void destroy() {
                logger.info("Destruyendo {}", this.nombre);
            }

            public double area() {
                return 0;
            }

            public double perimetro() {
                return 0;
            }

            public String describir() {
                return this.nombre + " area=" + String.format(Locale.ROOT, "%.2f", this.area()) + " perimetro=" + String.format(Locale.ROOT, "%.2f", this.perimetro());
            }

            public void escalar(int factor) {
                this.escala = this.escala * factor;
            }

            public final String linea() {
                return "* " + this.describir() + " (x" + String.valueOf(this.escala) + ")";
            }
        }

        class Rectangulo extends Figura {
            protected double ancho = 0.0;
            protected double alto = 0.0;

            public Rectangulo create(double aAncho, double aAlto) {
                super.create("Rectangulo");
                this.ancho = aAncho;
                this.alto = aAlto;
                return this;
            }

            @Override
            public double area() {
                return this.ancho * this.alto;
            }

            @Override
            public double perimetro() {
                return 2 * (this.ancho + this.alto);
            }

            @Override
            public void escalar(int factor) {
                super.escalar(factor);
                this.ancho = this.ancho * factor;
                this.alto = this.alto * factor;
            }
        }

        class Cuadrado extends Rectangulo {

            public Cuadrado create(double aLado) {
                super.create(aLado, aLado);
                this.nombre = "Cuadrado";
                return this;
            }

            @Override
            public String describir() {
                return "Cuadrado especial: " + super.describir();
            }
        }

        class Circulo extends Figura {
            protected int radio = 0;

            public Circulo create(int aRadio) {
                super.create("Circulo");
                this.radio = aRadio;
                return this;
            }

            @Override
            public double area() {
                return PI3 * this.radio * this.radio;
            }

            @Override
            public double perimetro() {
                return 2 * PI3 * this.radio;
            }

            @Override
            public String describir() {
                return "Circulo r=" + String.valueOf(this.radio) + " " + super.describir();
            }

            @Override
            public void escalar(int factor) {
                super.escalar(factor);
                this.radio = this.radio * factor;
            }
        }

        abstract class Operacion {

            public abstract int aplicar(int a, int b);

            public abstract String nombre();

            public final String informe(int a, int b) {
                return this.nombre() + "(" + String.valueOf(a) + ", " + String.valueOf(b) + ") = " + String.valueOf(this.aplicar(a, b));
            }
        }

        class Suma extends Operacion {

            @Override
            public int aplicar(int a, int b) {
                return a + b;
            }

            @Override
            public String nombre() {
                return "suma";
            }
        }

        class Resta extends Operacion {

            @Override
            public int aplicar(int a, int b) {
                return a - b;
            }

            @Override
            public String nombre() {
                return "resta";
            }
        }
    }
}
