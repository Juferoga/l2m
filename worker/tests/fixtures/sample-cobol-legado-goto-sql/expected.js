import * as nodeFs from "node:fs";
import { pathToFileURL } from "node:url";

const logger = console;

// TODO(legacy2modern): COBOL-COPY (linea 12) COPY PARAMETROS.

let regCliente = "                                                                                ";
let wsAccountId = 12345678;
let wsMonthTotal = new Array(12).fill(0n);
let wsIndex = 1;
let wsStatus = "00";
let sqlcode = 0;
let clientesEstado = "00";
const _cobol_area_0 = Buffer.from("3030303030303030303030", "hex");

let db = null;
let sqlResult = null;

export function useDb(connection) {
  db = connection;
}

async function mainLogic() {
  clientesEstado = fileOpen("CLIENTES", "CLIENTES.DAT", "I", false, true, 80);
  sqlResult = await sqlQuery("SELECT SALDO FROM CUENTAS WHERE ID = ?", [wsAccountId]);
  sqlcode = sqlResult.code;
  if (sqlResult.code === 0) {
    _cobolWriteNumber(_cobol_area_0, 0, 11, "trailing-overpunch", 11, true, sqlScaled(sqlResult.row[0], 2));
  }
  if (_cobolNumber(_cobol_area_0.subarray(0, 11), "trailing-overpunch", true) < 0n) {
    return 1;
  }
  wsMonthTotal[wsIndex - 1] = fitPic(_cobolNumber(_cobol_area_0.subarray(0, 11), "trailing-overpunch", true), 9);
  process.stdout.write(_cobolBytes(String(`SALDO CUENTA ${fmtPic(wsAccountId, 8, 0)}: ${_cobolDisplay(_cobol_area_0.subarray(0, 11), "trailing-overpunch", 11, 2, true)}`) + "\n"));
  clientesEstado = fileClose("CLIENTES", true);
  return -2;
}

function errorExit() {
  process.stdout.write(_cobolBytes(String(`SALDO NEGATIVO EN CUENTA ${fmtPic(wsAccountId, 8, 0)}`) + "\n"));
  wsStatus = "99";
  return -2;
}

async function flujo() {
  let actual = 0;
  let siguiente = 0;
  while (actual >= 0) {
    siguiente = -1;
    switch (actual) {
      case 0:
        siguiente = await mainLogic();
        break;
      case 1:
        siguiente = errorExit();
        break;
    }
    if (siguiente === -2) {
      return;
    } else if (siguiente >= 0) {
      actual = siguiente;
    } else if (actual >= 1) {
      return;
    } else {
      actual++;
    }
  }
}

export async function main() {
  await flujo();
}

function _cobolBytes(text) {
  const bytes = [];
  for (const ch of text) {
    const code = ch.codePointAt(0);
    if (code >= 0xE080 && code <= 0xE0FF) {
      bytes.push(code - 0xE000);
    } else {
      bytes.push(...Buffer.from(ch, "utf8"));
    }
  }
  return Buffer.from(bytes);
}

function _cobolText(data) {
  return Array.from(data, byte => String.fromCharCode(byte < 128 ? byte : 0xE000 + byte)).join("");
}

function _cobolWriteText(data, offset, width, text) {
  data.fill(32, offset, offset + width);
  _cobolBytes(text).copy(data, offset, 0, width);
}

function _cobolDisplayDigits(data, mode) {
  const leading = mode.startsWith("leading");
  const at = leading ? 0 : data.length - 1;
  if (mode.endsWith("separate")) {
    return [leading ? data.subarray(1) : data.subarray(0, at), data[at] === 45];
  }
  if (mode.endsWith("overpunch") && data[at] >= 112 && data[at] <= 121) {
    const digits = Buffer.from(data);
    digits[at] -= 64;
    return [digits, true];
  }
  return [data, false];
}

function _cobolNumber(data, mode, signed) {
  let value = 0n;
  if (mode === "binary") {
    for (const byte of data) {
      value = value * 256n + BigInt(byte);
    }
    return signed ? BigInt.asIntN(data.length * 8, value) : value;
  }
  if (mode === "packed") {
    for (let at = 0; at < data.length; at++) {
      value = value * 10n + BigInt(data[at] >> 4);
      if (at + 1 < data.length) {
        value = value * 10n + BigInt(data[at] & 15);
      }
    }
    return signed && (data.at(-1) & 15) === 13 ? -value : value;
  }
  const [text, negative] = _cobolDisplayDigits(data, mode);
  for (const byte of text) {
    value = value * 10n + BigInt(byte & 15);
  }
  return negative ? -value : value;
}

function _cobolWriteNumber(data, offset, width, mode, digits, signed, value) {
  const magnitude = (value < 0n ? -value : value) % 10n ** BigInt(digits);
  const negative = signed && value < 0n && magnitude !== 0n;
  if (mode === "binary") {
    let raw = BigInt.asUintN(width * 8, negative ? -magnitude : magnitude);
    for (let at = offset + width - 1; at >= offset; at--) {
      data[at] = Number(raw & 255n);
      raw >>= 8n;
    }
    return;
  }
  if (mode === "packed") {
    const sign = negative ? "d" : signed ? "c" : "f";
    Buffer.from(magnitude.toString().padStart(width * 2 - 1, "0") + sign, "hex").copy(data, offset);
    return;
  }
  let raw = magnitude.toString().padStart(digits, "0");
  const leading = mode.startsWith("leading");
  if (mode.endsWith("separate")) {
    const sign = negative ? "-" : "+";
    raw = leading ? sign + raw : raw + sign;
  } else if (mode.endsWith("overpunch") && negative) {
    const at = leading ? 0 : raw.length - 1;
    raw = raw.slice(0, at) + String.fromCharCode(raw.charCodeAt(at) + 64) + raw.slice(at + 1);
  }
  data.write(raw, offset, width, "ascii");
}

function _cobolDisplay(data, mode, digits, scale, signed) {
  let text;
  let negative;
  if (mode === "binary" || mode === "packed") {
    const value = _cobolNumber(data, mode, signed);
    negative = value < 0n || (mode === "packed" && signed && (data.at(-1) & 15) === 13);
    text = ((value < 0n ? -value : value) % 10n ** BigInt(digits)).toString().padStart(digits, "0");
  } else {
    const [raw, sign] = _cobolDisplayDigits(data, mode);
    text = _cobolText(raw);
    negative = sign;
  }
  if (scale) {
    text = text.slice(0, -scale) + "." + text.slice(-scale);
  }
  return (signed ? negative ? "-" : "+" : "") + text;
}

function _cobolNumeric(data, mode, digits, signed) {
  if (mode === "binary") {
    return true;
  }
  if (mode === "packed") {
    const nibbles = Array.from(data).flatMap(byte => [byte >> 4, byte & 15]);
    const sign = nibbles.pop();
    return (signed ? sign === 12 || sign === 13 : sign === 15)
      && nibbles.slice(-digits).every(digit => digit < 10)
      && nibbles.slice(0, -digits).every(digit => digit === 0);
  }
  if (mode.endsWith("separate") && ![43, 45].includes(data[mode.startsWith("leading") ? 0 : data.length - 1])) {
    return false;
  }
  const [text] = _cobolDisplayDigits(data, mode);
  return text.every(byte => byte >= 48 && byte <= 57);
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

async function sqlQuery(sql, params) {
  try {
    const { rows } = await db.query(sql, params);
    if (rows.length === 0) {
      return { code: 100, state: "02000", row: null };
    }
    if (rows.length > 1) {
      return { code: -811, state: "21000", row: null };
    }
    return { code: 0, state: "00000", row: rows[0] };
  } catch (error) {
    return sqlFailure(error);
  }
}

async function sqlUpdate(sql, params) {
  try {
    const { rowCount } = await db.query(sql, params);
    if (rowCount === 0) {
      return { code: 100, state: "02000", row: null };
    }
    return { code: 0, state: "00000", row: null };
  } catch (error) {
    return sqlFailure(error);
  }
}

async function sqlCommand(sql) {
  try {
    await db.query(sql, []);
    return { code: 0, state: "00000", row: null };
  } catch (error) {
    return sqlFailure(error);
  }
}

function sqlFailure(error) {
  logger.error(`Error SQL: ${error?.message ?? error}`);
  const state = typeof error?.sqlState === "string" ? error.sqlState : "HY000";
  return { code: -1, state, row: null };
}

function sqlScaled(value, scale) {
  if (value === null || value === undefined) {
    return 0n;
  }
  let text = String(value).trim();
  if (/e/i.test(text)) {
    text = Number(text).toFixed(scale);
  }
  const match = /^([+-]?)(\d*)(?:\.(\d*))?$/.exec(text);
  if (!match) {
    throw new Error(`valor decimal inválido: ${text}`);
  }
  const digits = `${match[2] || "0"}${(match[3] ?? "").padEnd(scale, "0").slice(0, scale)}`;
  const scaled = BigInt(digits);
  return match[1] === "-" ? -scaled : scaled;
}

function sqlInt(value) {
  return Number(sqlScaled(value, 0));
}

function sqlText(value, width) {
  const text = value === null || value === undefined ? "" : String(value);
  return width === 0 ? text : text.padEnd(width).slice(0, width);
}

const cobFiles = new Map();

function filePath(assigned) {
const path = String(assigned).trim();
if (!path.includes("/") && !path.includes("\\")) {
  const key = path.replace(/[^A-Za-z0-9_]/g, "_");
  for (const variable of [`DD_${key}`, `dd_${key}`]) {
  const value = process.env[variable];
  if (value) {
    return value;
  }
  }
}
return path;
}

function fileStatus(name, status, strict) {
if (strict && status[0] >= "1") {
  const reasons = {
  "10": "end of file",
  "35": "file does not exist",
  "37": "permission denied",
  "41": "file already open",
  "42": "file not open",
  "46": "read after end of file",
  "47": "input denied",
  "48": "output denied",
  };
  process.stderr.write(`libcob: error: ${reasons[status] ?? "permanent error"} (status = ${status}) for file ${name}\n`);
  process.exit(1);
}
return status;
}

function fileOpen(name, assigned, mode, optional, strict, fixedWidth) {
if (cobFiles.has(name)) {
  return fileStatus(name, "41", strict);
}
const path = filePath(assigned);
const exists = nodeFs.existsSync(path);
try {
  if (mode === "I") {
  if (!exists) {
    if (!optional) {
    return fileStatus(name, "35", strict);
    }
    cobFiles.set(name, { mode, width: fixedWidth, lines: [], next: 0, rest: null, record: "", ended: false });
    return "05";
  }
  if (fixedWidth) {
    if (nodeFs.statSync(path).isDirectory()) {
    return fileStatus(name, "37", strict);
    }
    const fd = nodeFs.openSync(path, "r");
    cobFiles.set(name, { mode, fd, width: fixedWidth, record: "", ended: false });
    return "00";
  }
  const lines = nodeFs.readFileSync(path, "utf8").split("\n");
  if (lines[lines.length - 1] === "") {
    lines.pop();
  }
  cobFiles.set(name, { mode, lines, next: 0, rest: null, record: "", ended: false });
  return "00";
  }
  let status = "00";
  if (mode === "E" && !exists) {
  if (!optional) {
    return fileStatus(name, "35", strict);
  }
  status = "05";
  }
  const fd = nodeFs.openSync(path, mode === "E" ? "a" : "w");
  cobFiles.set(name, { mode, fd, width: fixedWidth, pending: false });
  return status;
} catch (error) {
  const denied = ["EACCES", "EPERM", "EISDIR"].includes(error.code);
  return fileStatus(name, denied ? "37" : "30", strict);
}
}

function fileClose(name, strict) {
const file = cobFiles.get(name);
if (!file) {
  return fileStatus(name, "42", strict);
}
cobFiles.delete(name);
try {
  if (file.fd !== undefined) {
  if (file.pending) {
    nodeFs.writeSync(file.fd, "\n");
  }
  nodeFs.closeSync(file.fd);
  }
} catch {
  return fileStatus(name, "30", strict);
}
return "00";
}

function fileRead(name, width, strict, atEnd) {
const file = cobFiles.get(name);
if (!file || file.mode !== "I") {
  return fileStatus(name, "47", strict);
}
if (file.ended) {
  return fileStatus(name, "46", strict);
}
if (file.width) {
  const data = Buffer.alloc(width);
  let count = 0;
  try {
  if (file.fd !== undefined) {
    while (count < width) {
    const read = nodeFs.readSync(file.fd, data, count, width - count, null);
    if (read === 0) {
      break;
    }
    count += read;
    }
  }
  } catch {
  return fileStatus(name, "30", strict);
  }
  if (count === 0) {
  file.ended = true;
  return atEnd ? "10" : fileStatus(name, "10", strict);
  }
  file.record = (data.toString("latin1", 0, count) + file.record.slice(count)).padEnd(width, "\x00");
  return "00";
}
let line = file.rest;
file.rest = null;
if (line === null) {
  if (file.next >= file.lines.length) {
  file.ended = true;
  return atEnd ? "10" : fileStatus(name, "10", strict);
  }
  line = file.lines[file.next++];
  if (line.endsWith("\r")) {
  line = line.slice(0, -1);
  }
}
let status = "00";
if (line.length > width) {
  file.rest = line.slice(width);
  line = line.slice(0, width);
  status = "06";
}
file.record = line.padEnd(width);
return status;
}

function fileRecord(name) {
return cobFiles.get(name)?.record ?? "";
}

function fileWrite(name, text, when, lines, strict) {
const file = cobFiles.get(name);
if (!file || file.mode === "I") {
  return fileStatus(name, "48", strict);
}
try {
  if (file.width) {
  const data = Buffer.from(text.slice(0, file.width).padEnd(file.width), "latin1");
  let offset = 0;
  while (offset < data.length) {
    const written = nodeFs.writeSync(file.fd, data, offset, data.length - offset);
    if (written === 0) {
    return fileStatus(name, "30", strict);
    }
    offset += written;
  }
  } else {
  const advance = lines < 0 ? "\f" : lines === 0 ? "\r" : "\n".repeat(lines);
  const before = when === 1 ? advance : "";
  const after = when === 2 ? advance : when === 0 ? "\n" : "";
  file.pending = when === 1;
  nodeFs.writeSync(file.fd, before + text.replace(/ +$/, "") + after);
  }
} catch {
  return fileStatus(name, "30", strict);
}
return "00";
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  await main();
}
