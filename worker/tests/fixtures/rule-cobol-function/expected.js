import { pathToFileURL } from "node:url";

const logger = console;

let wsNombre = "  ana ruiz  ";
let wsTexto = "            ";
let wsA = -17;
let wsResto = 0;
let wsFecha = "        ";

export function main() {
  wsTexto = wsNombre.trim().toUpperCase().slice(0, 12).padEnd(12);
  wsResto = Number(fitPic(BigInt((wsA % 5 + 5) % 5), 4, true));
  wsFecha = currentDate().slice(0, 8).slice(0, 8).padEnd(8);
  logger.info(`${wsTexto} ${fmtPic(wsResto, 4, 0, true)}`);
}

function currentDate() {
  const now = new Date();
  const pad = (value) => String(Math.trunc(Math.abs(value))).padStart(2, "0");
  const offset = -now.getTimezoneOffset();
  const date = `${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}`;
  const time = `${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}${pad(now.getMilliseconds() / 10)}`;
  return `${date}${time}${offset < 0 ? "-" : "+"}${pad(offset / 60)}${pad(offset % 60)}`;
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
