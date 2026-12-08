import { pathToFileURL } from "node:url";

const logger = console;

let wsA = 10;
let wsB = 3;
let wsQ = 0;
let wsR = 0;
let wsAvg = 0n;
let wsName = "                    ";
let wsFlag = "N";
let wsItem = new Array(5).fill(0);
let wsI = 0;
let wsCount = 0;
let wsCode = "B1";

function mainPara() {
  wsQ = Number(fitPic(BigInt(Math.trunc(wsA / wsB)), 5));
  wsR = Number(fitPic(BigInt(wsA - wsQ * wsB), 5));
  wsAvg = fitPic(roundDiv(BigInt(wsA) * 10n ** 38n / BigInt(wsB), 10n ** 36n), 7);
  wsA = Number(fitPic(BigInt(wsA * 2), 5, true));
  wsCount = Number(fitPic(BigInt(wsCount + 3), 3));
  wsCount = Number(fitPic(BigInt(wsCount - 1), 3));
  wsAvg = fitPic(BigInt(wsA + wsB) * 10n ** 38n / 2n / 10n ** 36n, 7);
  wsName = "ANA                 ";
  wsFlag = "Y";
  if (wsFlag === "Y" && wsA > 5 || wsB === 3) {
    logger.info(`SI ${wsName}`);
  }
  if (wsA !== 0 && wsFlag !== "N") {
    logger.info(`A=${fmtPic(wsA, 5, 0, true)}`);
  }
  for (wsI = 1; wsI <= 5; wsI++) {
    wsItem[wsI - 1] = wsI;
    wsCount = Number(fitPic(BigInt(wsCount + wsItem[wsI - 1]), 3));
  }
  for (let i = 0; i < 3; i++) {
    logger.info("VUELTA");
  }
  while (wsCount >= 10) {
    wsCount = Number(fitPic(BigInt(wsCount - 10), 3));
  }
  if (wsA > 100) {
    logger.info("GRANDE");
  } else if (wsA > 10 && wsB < 5) {
    logger.info("MEDIO");
  } else {
    logger.info("PEQUENO");
  }
  switch (wsCode) {
    case "A1":
    case "B1":
      logger.info("CODIGO AB");
      break;
  }
  if (/^\d+$/.test(wsName)) {
    logger.info("NUMERICO");
  }
  wsName = "                    ";
  wsCount = 0;
  flujo(1, 2);
  logger.info(`FIN ${fmtPic(wsCount, 3, 0)}`);
  return -2;
}

function subPara() {
  if (wsCount > 0) {
    return 2;
  }
  logger.info("SUB");
  return -1;
}

function subExit() {
  return -1;
}

function flujo(inicio, fin) {
  let actual = 0;
  let siguiente = 0;
  actual = inicio;
  while (actual >= 0) {
    siguiente = -1;
    switch (actual) {
      case 0:
        siguiente = mainPara();
        break;
      case 1:
        siguiente = subPara();
        break;
      case 2:
        siguiente = subExit();
        break;
    }
    if (siguiente === -2) {
      return;
    } else if (siguiente >= 0) {
      actual = siguiente;
    } else if (actual === fin || actual >= 2) {
      return;
    } else {
      actual++;
    }
  }
}

export function main() {
  flujo(0, 2);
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
