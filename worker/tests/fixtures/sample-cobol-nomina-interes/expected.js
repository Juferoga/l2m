import { pathToFileURL } from "node:url";

const logger = console;

let wsEmployeeName = "ANA PRUEBA                    ";
let wsBaseSalary = 2500000_00n;
let wsOvertimeHours = 12;
let wsHourRate = 15625_50n;
let wsGrossPay = 0n;
let wsDeduction = 0n;
let wsNetPay = 0n;
let wsCategory = 2;
let wsPrincipal = 1000000_00n;
let wsRate = 125n;
let wsMonth = 0;
let wsInterest = 0n;

function mainProc() {
  payroll();
  interest();
  logger.info("PROCESO TERMINADO");
}

function payroll() {
  wsGrossPay = wsBaseSalary + BigInt(wsOvertimeHours) * wsHourRate;
  if (wsCategory === 1) {
    wsDeduction = 50000_00n;
  } else if (wsCategory >= 2 && wsCategory <= 3) {
    wsDeduction = 120000_00n;
  } else {
    wsDeduction = 0n;
  }
  wsNetPay = fitPic(wsGrossPay - wsDeduction, 11);
  if (wsCategory === 2 || wsCategory === 3) {
    logger.info(`EMPLEADO SENIOR: ${wsEmployeeName}`);
  }
  logger.info(`NETO A PAGAR: ${fmtPic(wsNetPay, 9, 2)}`);
}

function interest() {
  for (wsMonth = 1; wsMonth <= 12; wsMonth++) {
    wsInterest = fitPic(roundDiv(wsPrincipal * wsRate, 10000n), 9);
    wsPrincipal = fitPic(wsPrincipal + wsInterest, 11);
  }
  logger.info(`SALDO FINAL: ${fmtPic(wsPrincipal, 9, 2)}`);
}

export function main() {
  mainProc();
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
