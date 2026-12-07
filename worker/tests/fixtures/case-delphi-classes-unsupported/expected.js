import { pathToFileURL } from "node:url";

const logger = console;

// TODO(legacy2modern): DELPHI-UNKNOWN procedure TContador.Sumar(N : Integer);
// TODO(legacy2modern): DELPHI-UNKNOWN procedure TContador.Sumar(N, M : Integer);
// TODO(legacy2modern): DELPHI-CLASS class function TContador.Nuevo : TContador;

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

  valor2() {
    return this.valor;
  }
}

export function main() {
  c = new Contador().create(10);
  // TODO(legacy2modern): DELPHI-UNKNOWN C.Sumar(5)
  logger.info(c.valor2());
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
