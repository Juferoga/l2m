import { pathToFileURL } from "node:url";

const logger = console;

let wsA = 0;
let wsB = 10;
let wsC = 0;
let wsD = 3;

function mainPara() {
  wsA = -(-wsB);
  wsA = -(-wsB);
  wsC = -(-wsD);
  logger.info(`${fmtPic(wsA, 4, 0, true)} ${fmtPic(wsB, 4, 0, true)}`);
  if (wsC === wsD) {
    logger.info("C OK");
  }
}

export function main() {
  mainPara();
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
