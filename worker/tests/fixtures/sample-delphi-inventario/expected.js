import { pathToFileURL } from "node:url";

const logger = console;

const MAX_ITEMS = 5;
const TAX_RATE = 0.19;

let prices = new Array(5).fill(0n);
let stock = new Array(5).fill(0);
let i = 0;
let total = 0;
let amount = 0n;
let level = "";

export function itemValue(price, qty) {
  return price * BigInt(qty);
}

export function classify(units) {
  let result = "";
  if (units === 0) {
    result = "AGOTADO";
  } else if (units >= 1 && units <= 10) {
    result = "BAJO";
  } else if (units === 11 || units === 12 || units === 13 || units === 14 || units === 15) {
    result = "MEDIO";
  } else {
    result = "ALTO";
  }
  return result;
}

export function report(name, value) {
  logger.info(`${name}: ${formatScaled(roundDiv(value, 100n), 2)}`);
}

export function main() {
  for (i = 1; i <= MAX_ITEMS; i++) {
    prices[i - 1] = 1250_50n * BigInt(i) * 100n;
    stock[i - 1] = i * 4;
  }
  total = 0;
  amount = 0n;
  i = 1;
  while (i <= MAX_ITEMS) {
    amount = amount + itemValue(prices[i - 1], stock[i - 1]);
    total += stock[i - 1];
    i++;
  }
  do {
    i--;
  } while (i > 1);
  level = classify(total);
  logger.info(`Unidades: ${total} (${level})`);
  report("Valor inventario", amount);
  if (amount > 50000_0000n) {
    logger.info(`Inventario alto con impuesto: ${formatScaled(roundDiv(amount * (1_00n + 19n), 10000n), 2)}`);
  } else {
    logger.info("Inventario normal");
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
