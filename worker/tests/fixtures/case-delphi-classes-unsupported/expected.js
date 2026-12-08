import { pathToFileURL } from "node:url";

const logger = console;

let c = null;

class IFigura {

  area() {
    throw new Error("método abstracto sin implementación");
  }
}

class Contador {
  constructor() {
    this.valor = 0;
  }

  create(inicial) {
    this.valor = inicial;
    return this;
  }

  sumar(n) {
    this.valor = this.valor + n;
  }

  sumar2(n, m) {
    this.valor = this.valor + n + m;
  }

  valor2() {
    return this.valor;
  }
}

function contadorNuevo() {
  return new Contador().create(0);
}

export function main() {
  c = new Contador().create(10);
  c.sumar(5);
  logger.info(c.valor2());
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
