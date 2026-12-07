import { pathToFileURL } from "node:url";

const logger = console;

let tarifa = null;
let montos = null;
let nombres = null;
let caja = null;

class ITarifa {

  calcular(monto) {
    throw new Error("método abstracto sin implementación");
  }

  nombre() {
    throw new Error("método abstracto sin implementación");
  }
}

class TarifaFija extends ITarifa {
  constructor() {
    super();
    this.valor = 0;
  }

  nombre() {
    return "fija";
  }

  create(aValor) {
    this.valor = aValor;
    return this;
  }

  calcular(monto) {
    return monto + this.valor;
  }
}

class TarifaPorcentual extends ITarifa {
  constructor() {
    super();
    this.porcentaje = 0;
  }

  create(aPorcentaje) {
    this.porcentaje = aPorcentaje;
    return this;
  }

  calcular(monto) {
    return monto + Math.trunc(monto * this.porcentaje / 100);
  }

  nombre() {
    return `porcentual ${this.porcentaje}%`;
  }
}

class ParInteger {
  constructor() {
    this.primero = 0;
    this.segundo = 0;
  }

  create(aPrimero, aSegundo) {
    this.primero = aPrimero;
    this.segundo = aSegundo;
    return this;
  }

  primero2() {
    return this.primero;
  }

  segundo2() {
    return this.segundo;
  }

  intercambiar() {
    let temporal = 0;
    temporal = this.primero;
    this.primero = this.segundo;
    this.segundo = temporal;
  }
}

class ParString {
  constructor() {
    this.primero = "";
    this.segundo = "";
  }

  create(aPrimero, aSegundo) {
    this.primero = aPrimero;
    this.segundo = aSegundo;
    return this;
  }

  primero2() {
    return this.primero;
  }

  segundo2() {
    return this.segundo;
  }

  intercambiar() {
    let temporal = "";
    temporal = this.primero;
    this.primero = this.segundo;
    this.segundo = temporal;
  }
}

class CajaDouble {
  constructor() {
    this.valor = 0;
    this.usos = 0;
  }

  guardar(aValor) {
    this.valor = aValor;
    this.usos++;
  }

  sacar() {
    return this.valor;
  }
}

export function aplicar(tarifa2, monto) {
  return `${tarifa2.nombre()}: ${tarifa2.calcular(monto)}`;
}

export function main() {
  tarifa = new TarifaFija().create(1500);
  logger.info(aplicar(tarifa, 20000));
  tarifa = new TarifaPorcentual().create(19);
  logger.info(aplicar(tarifa, 20000));
  logger.info(tarifa.nombre());
  montos = new ParInteger().create(120, 45);
  logger.info(`Par: ${montos.primero2()} y ${montos.segundo2()}`);
  montos.intercambiar();
  logger.info(`Intercambiado: ${montos.primero2()} y ${montos.segundo2()}`);
  logger.info(`Suma: ${montos.primero2() + montos.segundo2()}`);
  nombres = new ParString().create("ana", "luis");
  nombres.intercambiar();
  logger.info(`${nombres.primero2()} antes que ${nombres.segundo2()}`);
  caja = new CajaDouble();
  caja.guardar(12.5);
  caja.guardar(caja.sacar() * 2);
  logger.info(`Caja: ${String(Number(caja.sacar().toPrecision(15)))} en ${caja.usos} usos`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
