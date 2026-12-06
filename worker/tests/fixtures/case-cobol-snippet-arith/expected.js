import { pathToFileURL } from "node:url";

const logger = console;

let wsTotalAmount = 0n;
let wsPrice = 0;
let wsQty = 0;

export function main() {
  wsTotalAmount = BigInt(wsPrice) * BigInt(wsQty) * 100n;
  if (wsTotalAmount > 1000_50n) {
    logger.info("DESCUENTO");
    wsTotalAmount -= 50_00n;
  }
  logger.info(`TOTAL: ${formatScaled(wsTotalAmount, 2)}`);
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
