import { pathToFileURL } from "node:url";

const logger = console;

let wsCapital = 987654321012345_67n;
let wsTasa = 123457n;
let wsInteres = 0n;
let wsInteresT = 0n;
let wsCuota = 0n;
let wsParte = 0n;
let wsFactor = 1_07n;
let wsSaldo = 0n;
let wsTotal = 0n;

export function main() {
  wsInteres = fitPic(roundDiv(wsCapital * wsTasa, 1000000n), 17);
  logger.info(`INTERES: ${fmtPic(wsInteres, 15, 2)}`);
  wsInteresT = fitPic(wsCapital * wsTasa / 1000000n, 17);
  logger.info(`INTERES TRUNCADO: ${fmtPic(wsInteresT, 15, 2)}`);
  wsCuota = fitPic(roundDiv(wsCapital * 10n ** 38n / 7n * 10n ** 38n / 3n * 10n ** 38n / 11n, 10n ** 112n), 17);
  logger.info(`CUOTA: ${fmtPic(wsCuota, 13, 4)}`);
  wsCuota = fitPic(wsCapital * 10n ** 38n / wsFactor * 10n ** 38n / 12n / 10n ** 72n, 17);
  logger.info(`CUOTA TRUNCADA: ${fmtPic(wsCuota, 13, 4)}`);
  wsParte = fitPic(roundDiv(wsCapital * 10n ** 38n / 3n * 7n * 10n ** 38n / 11n, 10n ** 74n), 17);
  logger.info(`PARTE: ${fmtPic(wsParte, 13, 4)}`);
  wsParte = fitPic(wsInteres * 10n ** 38n / 9n * 10n ** 38n / 1_5n * 10n ** 38n / 360n / 10n ** 110n, 17);
  logger.info(`PARTE DIARIA: ${fmtPic(wsParte, 13, 4)}`);
  wsSaldo = wsInteres - wsCapital;
  logger.info(`SALDO: ${fmtPic(wsSaldo, 15, 2, true)}`);
  wsTotal = fitPic(roundDiv(wsCapital * wsTasa * wsFactor + wsCapital * 100000000n, 100000000n), 18);
  logger.info(`TOTAL: ${fmtPic(wsTotal, 16, 2)}`);
}

function fitPic(value, width, signed = false) {
  const limit = 10n ** BigInt(width);
  const kept = value % limit;
  return signed || kept >= 0n ? kept : -kept;
}

function roundDiv(value, divisor) {
  const half = divisor / 2n;
  return (value < 0n ? value - half : value + half) / divisor;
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
