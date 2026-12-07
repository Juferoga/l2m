import { pathToFileURL } from "node:url";

const logger = console;

let cuenta = null;
let ahorro = null;
let primero = null;
let actual = null;
let nuevo = null;
let suma = 0;
let i = 0;

class Cuenta {
  constructor() {
    this.titular = "";
    this.saldo = 0n;
    this.movimientos = 0;
    this.tasa = 0;
  }

  registrar(detalle) {
    this.movimientos++;
    logger.info(`  [${this.movimientos}] ${detalle}`);
  }

  setTasa(valor) {
    if (valor < 0) {
      this.tasa = 0;
    } else if (valor > 10) {
      this.tasa = 10;
    } else {
      this.tasa = valor;
    }
  }

  getEstado() {
    let result = "";
    if (this.saldo > 1000_0000n) {
      result = "holgada";
    } else if (this.saldo > 0n) {
      result = "ajustada";
    } else {
      result = "sin fondos";
    }
    return result;
  }

  create(aTitular, aSaldo) {
    this.titular = aTitular;
    this.saldo = aSaldo;
    this.movimientos = 0;
    this.tasa = 0.5;
    logger.info(`Cuenta abierta: ${this.titular}`);
    return this;
  }

  destroy() {
    logger.info(`Cuenta cerrada: ${this.titular}`);
  }

  depositar(monto) {
    this.saldo = this.saldo + monto;
    this.registrar(`deposito ${formatScaled(roundDiv(monto, 100n), 2)}`);
  }

  retirar(monto) {
    let result = false;
    if (monto > this.saldo) {
      this.registrar(`retiro rechazado ${formatScaled(roundDiv(monto, 100n), 2)}`);
      result = false;
      return result;
    }
    this.saldo = this.saldo - monto;
    this.registrar(`retiro ${formatScaled(roundDiv(monto, 100n), 2)}`);
    result = true;
    return result;
  }

  resumen() {
    return `${this.titular} saldo=${formatScaled(roundDiv(this.saldo, 100n), 2)} tasa=${String(Number(this.tasa.toPrecision(15)))}`;
  }
}

class CuentaAhorro extends Cuenta {
  constructor() {
    super();
    this.meta = 0n;
  }

  create(aTitular, aSaldo, aMeta) {
    super.create(aTitular, aSaldo);
    this.meta = aMeta;
    this.setTasa(2.25);
    return this;
  }

  resumen2() {
    return `${super.resumen()} meta=${formatScaled(roundDiv(this.meta, 100n), 2)}`;
  }

  faltante() {
    let result = 0n;
    if (this.saldo >= this.meta) {
      result = 0n;
    } else {
      result = this.meta - this.saldo;
    }
    return result;
  }
}

class Nodo {
  constructor() {
    this.valor = 0;
    this.siguiente = null;
  }

  create(aValor) {
    this.valor = aValor;
    this.siguiente = null;
    return this;
  }
}

export function main() {
  cuenta = new Cuenta().create("Ana Ruiz", 1000_5000n);
  cuenta.depositar(250_2500n);
  if (cuenta.retirar(5000_0000n)) {
    logger.info("Retiro aprobado");
  } else {
    logger.info("Retiro denegado");
  }
  cuenta.retirar(100_1000n);
  cuenta.titular = "Ana M. Ruiz";
  cuenta.setTasa(99);
  logger.info(cuenta.resumen());
  logger.info(`Movimientos: ${cuenta.movimientos}`);
  logger.info(`Estado: ${cuenta.getEstado()}`);
  ahorro = new CuentaAhorro().create("Luis Mora", 300_0000n, 800_7500n);
  ahorro.depositar(99_9900n);
  logger.info(ahorro.resumen2());
  logger.info(`Faltante: ${formatScaled(roundDiv(ahorro.faltante(), 100n), 2)}`);
  ahorro.meta = 350_0000n;
  logger.info(`Faltante: ${formatScaled(roundDiv(ahorro.faltante(), 100n), 2)}`);
  ahorro.depositar(20_0000n);
  logger.info(`Estado: ${ahorro.getEstado()} / faltante ${formatScaled(roundDiv(ahorro.faltante(), 100n), 2)}`);
  cuenta = ahorro;
  logger.info(`Alias: ${cuenta.titular}`);
  primero = new Nodo().create(10);
  actual = primero;
  for (i = 2; i <= 4; i++) {
    nuevo = new Nodo().create(i * 10);
    actual.siguiente = nuevo;
    actual = nuevo;
  }
  suma = 0;
  actual = primero;
  while (actual !== null) {
    suma += actual.valor;
    actual = actual.siguiente;
  }
  logger.info(`Suma de la lista: ${suma}`);
  if (primero.siguiente.siguiente.siguiente.siguiente === null) {
    logger.info("Fin de la lista");
  }
  if (ahorro !== null) {
    ahorro.destroy();
  }
}

function roundDiv(value, divisor) {
  const half = divisor / 2n;
  return (value < 0n ? value - half : value + half) / divisor;
}

function formatScaled(value, scale) {
  const sign = value < 0n ? "-" : "";
  const digits = (value < 0n ? -value : value).toString().padStart(scale + 1, "0");
  if (scale === 0) {
    return sign + digits;
  }
  return `${sign}${digits.slice(0, -scale)}.${digits.slice(-scale)}`;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
