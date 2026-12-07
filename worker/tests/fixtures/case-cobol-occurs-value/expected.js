import { pathToFileURL } from "node:url";

const logger = console;

let wsI = 0;
let wsPendientes = 0;
let wsEstado = new Array(7).fill("P");
let wsCodigo = new Array(7).fill("AB  ");
let wsCant = new Array(7).fill(5);
let wsPrecio = new Array(7).fill(-1_25n);
let wsNota = new Array(7).fill(0);
let wsDigito = new Array(5).fill(3);

export function main() {
  for (wsI = 1; wsI <= 7; wsI++) {
    if (wsEstado[wsI - 1] === "P") {
      wsPendientes = Number(fitPic(BigInt(wsPendientes + 1), 1));
    }
  }
  logger.info(`${fmtPic(wsPendientes, 1, 0)} ${wsCodigo[0]}${fmtPic(wsCant[1], 3, 0)}`);
  logger.info(`${fmtPic(wsPrecio[2], 3, 2, true)} ${fmtPic(wsNota[3], 2, 0)} ${fmtPic(wsDigito[4], 1, 0)}`);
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
