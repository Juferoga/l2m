import { pathToFileURL } from "node:url";

const logger = console;

const PI3 = 3.14;

let figuras = new Array(4).fill(null);
let operaciones = new Array(2).fill(null);
let total = 0;
let i = 0;

class Figura {
  constructor() {
    this.nombre = "";
    this.escala = 0;
  }

  create(aNombre) {
    this.nombre = aNombre;
    this.escala = 1;
    return this;
  }

  destroy() {
    logger.info(`Destruyendo ${this.nombre}`);
  }

  area() {
    return 0;
  }

  perimetro() {
    return 0;
  }

  describir() {
    return `${this.nombre} area=${this.area().toFixed(2)} perimetro=${this.perimetro().toFixed(2)}`;
  }

  escalar(factor) {
    this.escala = this.escala * factor;
  }

  linea() {
    return `* ${this.describir()} (x${this.escala})`;
  }
}

class Rectangulo extends Figura {
  constructor() {
    super();
    this.ancho = 0;
    this.alto = 0;
  }

  create(aAncho, aAlto) {
    super.create("Rectangulo");
    this.ancho = aAncho;
    this.alto = aAlto;
    return this;
  }

  area() {
    return this.ancho * this.alto;
  }

  perimetro() {
    return 2 * (this.ancho + this.alto);
  }

  escalar(factor) {
    super.escalar(factor);
    this.ancho = this.ancho * factor;
    this.alto = this.alto * factor;
  }
}

class Cuadrado extends Rectangulo {

  create(aLado) {
    super.create(aLado, aLado);
    this.nombre = "Cuadrado";
    return this;
  }

  describir() {
    return `Cuadrado especial: ${super.describir()}`;
  }
}

class Circulo extends Figura {
  constructor() {
    super();
    this.radio = 0;
  }

  create(aRadio) {
    super.create("Circulo");
    this.radio = aRadio;
    return this;
  }

  area() {
    return PI3 * this.radio * this.radio;
  }

  perimetro() {
    return 2 * PI3 * this.radio;
  }

  describir() {
    return `Circulo r=${this.radio} ${super.describir()}`;
  }

  escalar(factor) {
    super.escalar(factor);
    this.radio = this.radio * factor;
  }
}

class Operacion {

  aplicar(a, b) {
    throw new Error("método abstracto sin implementación");
  }

  nombre() {
    throw new Error("método abstracto sin implementación");
  }

  informe(a, b) {
    return `${this.nombre()}(${a}, ${b}) = ${this.aplicar(a, b)}`;
  }
}

class Suma extends Operacion {

  aplicar(a, b) {
    return a + b;
  }

  nombre() {
    return "suma";
  }
}

class Resta extends Operacion {

  aplicar(a, b) {
    return a - b;
  }

  nombre() {
    return "resta";
  }
}

export function mostrar(f) {
  logger.info(f.linea());
}

export function main() {
  figuras[0] = new Rectangulo().create(3, 4.5);
  figuras[1] = new Cuadrado().create(2);
  figuras[2] = new Circulo().create(5);
  figuras[3] = new Figura().create("Generica");
  total = 0;
  for (i = 1; i <= 3; i++) {
    mostrar(figuras[i - 1]);
    total = total + figuras[i - 1].area();
  }
  logger.info(`Area total: ${total.toFixed(2)}`);
  for (i = 1; i <= 3; i++) {
    figuras[i - 1].escalar(2);
  }
  logger.info("Despues de escalar");
  for (i = 1; i <= 4; i++) {
    logger.info(figuras[i - 1].describir());
  }
  logger.info(`Escala del circulo: ${figuras[3 - 1].escala}`);
  for (i = 1; i <= 4; i++) {
    if (figuras[i - 1] !== null) {
      figuras[i - 1].destroy();
    }
  }
  operaciones[0] = new Suma();
  operaciones[1] = new Resta();
  for (i = 1; i <= 2; i++) {
    logger.info(operaciones[i - 1].informe(10, 4));
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
