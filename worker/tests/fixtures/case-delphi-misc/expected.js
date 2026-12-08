import { pathToFileURL } from "node:url";

const logger = console;

let s = "";
let t = "";
let n = 0;
let k = 0;
let x = 0;
let ok = false;
let c = "";
let e = null;

class DelphiException extends Error {
  constructor() {
    super();
    this.message = "";
  }

  create(msg) {
    this.message = msg;
    return this;
  }
}

export function swap(a, b) {
  let tmp = 0;
  tmp = a;
  a = b;
  b = tmp;
}

export function fact(n2) {
  let result = 0;
  if (n2 <= 1) {
    result = 1;
  } else {
    result = n2 * fact(n2 - 1);
  }
  return result;
}

export function sign(v) {
  let result = 0;
  result = 0;
  if (v > 0) {
    return 1;
  }
  if (v < 0) {
    result = -1;
    return result;
  }
  return result;
}

export function main() {
  s = "Hola";
  t = `${s.toUpperCase()} ${s.slice(1, 4)}`;
  n = t.length;
  k = t.indexOf("LA") + 1;
  x = n / 4;
  ok = n % 2 === 0 && k !== 0;
  c = s.slice(0, 1);
  logger.info(`${s} ${n} ${x.toFixed(3)} ${String(ok).toUpperCase()}`);
  if (c >= "A" && c <= "Z" || c === "h") {
    logger.info("Mayuscula");
  }
  for (n = 10; n >= 1; n--) {
    if (n === 5) {
      continue;
    }
    if (n === 2) {
      break;
    }
    logger.info(n);
  }
  k = Math.trunc(Number.parseInt("42", 10) / 5);
  logger.info(`${fact(5)} ${String(Number(Math.sqrt(16.0).toPrecision(15)))}`);
  logger.info(`${k} de ${s}: ${x.toFixed(2)}`);
  swap(n, k);
  switch (sign(-3)) {
    case -1:
      logger.info("neg");
      break;
    case 0:
      logger.info("cero");
      break;
    case 1:
      logger.info("pos");
      break;
  }
  try {
    k = Math.trunc(k / n);
  } catch (caught) {
    if (caught instanceof DelphiException) {
      e = caught;
      logger.info("Error");
    } else {
      throw caught;
    }
  }
  try {
    logger.info("cuerpo");
  } finally {
    logger.info("fin");
  }
  // TODO(legacy2modern): DELPHI-GOTO goto Fin
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
