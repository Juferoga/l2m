import { pathToFileURL } from "node:url";

const logger = console;

let wsPrecioTxt = "  1234.56CR ";
let wsPrecio = 0n;
let wsRedondo = 0n;
let wsCantidad = 0;
let wsRechazos = 0;

export function main() {
  if (testNumval(wsPrecioTxt) !== 0) {
    wsRechazos = Number(fitPic(BigInt(wsRechazos + 1), 4));
  } else {
    wsPrecio = fitPic(numval(wsPrecioTxt, 2), 9, true);
    wsRedondo = fitPic(roundDiv(numval(wsPrecioTxt, 18) * 2n, 100000000000000000n), 8, true);
    wsCantidad = Number(fitPic(numval(" 42 ", 0), 4));
  }
  logger.info(`${fmtPic(wsPrecio, 7, 2, true)} ${fmtPic(wsRedondo, 7, 1, true)} ${fmtPic(wsCantidad, 4, 0)}`);
  logger.info(`RECHAZOS ${fmtPic(wsRechazos, 4, 0)}`);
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

function numval(text, scale) {
  let end = text.length;
  while (end > 0 && (text[end - 1] === " " || text[end - 1] === "\0")) {
    end--;
  }
  let digits = "";
  let decimals = 0;
  let point = false;
  let sign = 0;
  for (let i = 0; i < end; i++) {
    const ch = text[i];
    const pair = text.slice(i, i + 2).toUpperCase();
    if (i + 1 < end && (pair === "CR" || pair === "DB")) {
      sign = -1;
      break;
    }
    if (ch >= "0" && ch <= "9") {
      if (ch === "0" && digits === "" && !point) {
        continue;
      }
      digits += ch;
      decimals += point ? 1 : 0;
    } else if (ch === "+" || ch === "-") {
      sign = sign === 0 ? (ch === "-" ? -1 : 1) : sign;
    } else if (ch === ".") {
      point = true;
    }
  }
  digits = decimals > scale
    ? digits.slice(0, digits.length - (decimals - scale))
    : digits + "0".repeat(scale - decimals);
  const value = BigInt(digits === "" ? "0" : digits);
  return sign < 0 ? -value : value;
}

function testNumval(text) {
  const size = text.length;
  const digit = (ch) => ch >= "0" && ch <= "9";
  if (size === 0) {
    return 1;
  }
  let n = 0;
  let sign = false;
  for (; n < size; n++) {
    const ch = text[n];
    if (digit(ch) || ch === ".") {
      break;
    }
    if (ch === "+" || ch === "-") {
      if (sign) {
        return n + 1;
      }
      sign = true;
    } else if (ch !== " ") {
      return n + 1;
    }
  }
  if (n === size) {
    return size + 1;
  }
  let digits = 0;
  let point = false;
  let space = false;
  for (; n < size; n++) {
    const ch = text[n];
    if (digit(ch)) {
      digits++;
      if (digits > 38 || space) {
        return n + 1;
      }
    } else if (ch === ".") {
      if (point || space) {
        return n + 1;
      }
      point = true;
      if (digits > 0 && !digit(text[n - 1])) {
        return n + 1;
      }
      if (digits === 0 && n < size - 1 && !digit(text[n + 1])) {
        return n + 2;
      }
    } else if (ch === " ") {
      space = true;
    } else if (ch === "+" || ch === "-") {
      if (sign) {
        return n + 1;
      }
      n++;
      break;
    } else if (ch === "C" || ch === "D") {
      if (sign) {
        return n + 1;
      }
      if (n < size - 1 && text[n + 1] === (ch === "C" ? "R" : "B")) {
        n += 2;
        break;
      }
      return n + 2;
    } else {
      return n + 1;
    }
  }
  if (digits === 0) {
    return size + 1;
  }
  for (; n < size; n++) {
    if (text[n] !== " ") {
      return n + 1;
    }
  }
  return 0;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
