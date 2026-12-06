import { pathToFileURL } from "node:url";

const logger = console;

let roundDivValue = 5;
let fmtPicValue = 6;
let fitPicValue = 6;
let formatScaledValue = 6;
let roundHalfEvenValue = 6;
let scaleFloatValue = 6;
let decAdd = 6;
let pow10 = 6;
let big = 6;
let strconv = 6;
let strings = 6;
let self = 6;
let locale = 6;
let decimal = 6;
let roundHalfEvenX = 6;
let wsAmt = 10_25n;
let wsEd = "";
let wsT = 0n;

function editarWsEd(valor) {
  let digitos = "";
  let result = "";
  digitos = fmtPic(valor, 4, 2);
  result = "";
  if (digitos.slice(0, 1) === "0") {
    result += " ";
  } else {
    result += digitos.slice(0, 1);
  }
  if (digitos.slice(0, 1) === "0") {
    result += " ";
  } else {
    result += ",";
  }
  if (digitos.slice(0, 2) === "00") {
    result += " ";
  } else {
    result += digitos.slice(1, 2);
  }
  if (digitos.slice(0, 3) === "000") {
    result += " ";
  } else {
    result += digitos.slice(2, 3);
  }
  result += digitos.slice(3, 4);
  result += ".";
  result += digitos.slice(5, 6);
  result += digitos.slice(6, 7);
  return result;
}

function mainPara() {
  wsT = fitPic(roundDiv(wsAmt * 10n ** 38n / 3n, 10n ** 38n), 9);
  wsT = fitPic(roundDiv(wsAmt * 10n ** 38n / 7n, 10n ** 38n), 9);
  wsEd = editarWsEd(wsAmt);
  roundDivValue = Number(fitPic(BigInt(roundDivValue + fmtPicValue + fitPicValue + big + formatScaledValue + scaleFloatValue + decAdd + pow10 + strconv + strings + self + locale + decimal + roundHalfEvenValue), 4));
  logger.info(`${wsEd} ${fmtPic(wsT, 7, 2)} ${fmtPic(roundDivValue, 4, 0)}`);
  roundDivP();
  fmtPicP();
}

function roundDivP() {
  logger.info("P1");
}

function fmtPicP() {
  logger.info("P2");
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
