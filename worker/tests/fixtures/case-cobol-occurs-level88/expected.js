import { pathToFileURL } from "node:url";

const logger = console;

let wsTotalPedidos = 6;
let wsI = 0;
let wsCodigo = new Array(6).fill("");
let wsCanal = new Array(6).fill("");
let wsPrioridad = new Array(6).fill(0);
let wsCantidad = new Array(6).fill(0);
let wsPrecio = new Array(6).fill(0n);
let wsImporte = new Array(6).fill(0n);
let wsEstado = new Array(6).fill("");
let wsAceptados = 0;
let wsRechazados = 0;
let wsUrgentes = 0;
let wsUnidadesWeb = 0;
let wsUnidadesTienda = 0;
let wsTotal = 0n;
let wsRecargo = 0n;
let wsMotivo = "                    ";

function principal() {
  cargar();
  for (wsI = 1; wsI <= wsTotalPedidos; wsI++) {
    procesar();
  }
  resumen();
}

function cargar() {
  wsCodigo[0] = "P001";
  wsCanal[0] = "W";
  wsPrioridad[0] = 2;
  wsCantidad[0] = 3;
  wsPrecio[0] = 1250_50n;
  wsCodigo[1] = "P002";
  wsCanal[1] = "T";
  wsPrioridad[1] = 5;
  wsCantidad[1] = 10;
  wsPrecio[1] = 200_00n;
  wsCodigo[2] = "P003";
  wsCanal[2] = "K";
  wsPrioridad[2] = 1;
  wsCantidad[2] = 4;
  wsPrecio[2] = 99_50n;
  wsCodigo[3] = "P004";
  wsCanal[3] = "W";
  wsPrioridad[3] = 4;
  wsCantidad[3] = 0;
  wsPrecio[3] = 80_00n;
  wsCodigo[4] = "P005";
  wsCanal[4] = "X";
  wsPrioridad[4] = 2;
  wsCantidad[4] = 2;
  wsPrecio[4] = 10_00n;
  wsCodigo[5] = "P006";
  wsCanal[5] = "W";
  wsPrioridad[5] = 9;
  wsCantidad[5] = 500;
  wsPrecio[5] = 9999_99n;
  for (wsI = 1; wsI <= wsTotalPedidos; wsI++) {
    wsEstado[wsI - 1] = "P";
    wsImporte[wsI - 1] = 0n;
  }
}

function procesar() {
  if (wsCantidad[wsI - 1] === 0) {
    wsMotivo = "SIN CANTIDAD        ";
    rechazar();
    return;
  }
  if (!(wsCanal[wsI - 1] === "W" || (wsCanal[wsI - 1] === "T" || wsCanal[wsI - 1] === "K"))) {
    wsMotivo = "CANAL INVALIDO      ";
    rechazar();
    return;
  }
  if (BigInt(wsCantidad[wsI - 1]) * wsPrecio[wsI - 1] < 1000000_00n && BigInt(wsCantidad[wsI - 1]) * wsPrecio[wsI - 1] > -1000000_00n) {
    wsImporte[wsI - 1] = fitPic(BigInt(wsCantidad[wsI - 1]) * wsPrecio[wsI - 1], 8);
  } else {
    wsMotivo = "DESBORDE            ";
    rechazar();
    return;
  }
  if (wsCanal[wsI - 1] === "W") {
    wsUnidadesWeb = Number(fitPic(BigInt(wsUnidadesWeb + wsCantidad[wsI - 1]), 5));
  } else if (wsCanal[wsI - 1] === "T" || wsCanal[wsI - 1] === "K") {
    wsUnidadesTienda = Number(fitPic(BigInt(wsUnidadesTienda + wsCantidad[wsI - 1]), 5));
  } else {
    logger.info("CANAL SIN CLASIFICAR");
  }
  if (wsPrioridad[wsI - 1] >= 1 && wsPrioridad[wsI - 1] <= 3) {
    wsUrgentes = Number(fitPic(BigInt(wsUrgentes + 1), 3));
    wsRecargo = fitPic((wsRecargo * 10n ** 38n + wsImporte[wsI - 1] * 2n * 10n ** 38n / 100n) / 10n ** 38n, 8);
  }
  wsTotal = fitPic(wsTotal + wsImporte[wsI - 1], 10);
  wsEstado[wsI - 1] = "S";
  wsAceptados = Number(fitPic(BigInt(wsAceptados + 1), 3));
  logger.info(`PEDIDO ${wsCodigo[wsI - 1]} IMPORTE ${fmtPic(wsImporte[wsI - 1], 6, 2)}`);
}

function rechazar() {
  wsEstado[wsI - 1] = "N";
  wsRechazados = Number(fitPic(BigInt(wsRechazados + 1), 3));
  logger.info(`RECHAZADO ${wsCodigo[wsI - 1]} ${wsMotivo.trim()}`);
}

function resumen() {
  for (wsI = 1; wsI <= wsTotalPedidos; wsI++) {
    if (wsEstado[wsI - 1] === "S") {
      logger.info(`${wsCodigo[wsI - 1]} OK`);
    } else if (wsEstado[wsI - 1] === "N") {
      logger.info(`${wsCodigo[wsI - 1]} RECHAZADO`);
    } else {
      logger.info(`${wsCodigo[wsI - 1]} PENDIENTE`);
    }
  }
  logger.info(`ACEPTADOS: ${fmtPic(wsAceptados, 3, 0)}`);
  logger.info(`RECHAZADOS: ${fmtPic(wsRechazados, 3, 0)}`);
  logger.info(`URGENTES: ${fmtPic(wsUrgentes, 3, 0)}`);
  logger.info(`UNIDADES WEB: ${fmtPic(wsUnidadesWeb, 5, 0)}`);
  logger.info(`UNIDADES TIENDA: ${fmtPic(wsUnidadesTienda, 5, 0)}`);
  logger.info(`TOTAL: ${fmtPic(wsTotal, 8, 2)}`);
  logger.info(`RECARGO: ${fmtPic(wsRecargo, 6, 2)}`);
}

export function main() {
  principal();
}

function fitPic(value, width, signed = false) {
  const limit = 10n ** BigInt(width);
  const kept = value % limit;
  return signed || kept >= 0n ? kept : -kept;
}

function fmtPic(value, digits, scale, signed = false) {
  const scaled = BigInt(value);
  const width = digits + scale;
  let text = (scaled < 0n ? -scaled : scaled).toString().padStart(width, "0").slice(-width);
  if (scale > 0) {
    text = `${text.slice(0, digits)}.${text.slice(digits)}`;
  }
  if (!signed) {
    return text;
  }
  return (scaled < 0n ? "-" : "+") + text;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
