import { pathToFileURL } from "node:url";

const logger = console;

let localcontext = 5;
let decDiv = 5;
let wsAmt = 10_25n;
let wsT = 0n;

function mainPara() {
  wsT = fitPic(roundDiv(wsAmt * 10n ** 38n / 7n, 10n ** 38n), 9);
  logger.info(`${fmtPic(wsT, 7, 2)}${fmtPic(localcontext, 4, 0)}${fmtPic(decDiv, 4, 0)}`);
}

export function main() {
  mainPara();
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
