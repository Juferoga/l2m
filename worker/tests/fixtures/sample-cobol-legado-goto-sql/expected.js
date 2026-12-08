import * as nodeFs from "node:fs";
import { pathToFileURL } from "node:url";

const logger = console;

// TODO(legacy2modern): COBOL-REDEFINES (linea 15) 01 WS-BALANCE-TEXT REDEFINES WS-BALANCE PIC X(11).
// TODO(legacy2modern): COBOL-COPY (linea 12) COPY PARAMETROS.

let regCliente = "                                                                                ";
let wsAccountId = 12345678;
let wsBalance = 0n;
let wsMonthTotal = new Array(12).fill(0n);
let wsIndex = 1;
let wsStatus = "00";
let sqlcode = 0;
let clientesEstado = "00";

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
    wsBalance = sqlScaled(sqlResult.row[0], 2);
  }
  if (wsBalance < 0n) {
    // TODO(legacy2modern): COBOL-GOTO (linea 28) GO TO ERROR-EXIT
    //   sin el salto, el flujo sigue de largo; revisar si corresponde return o break
  }
  wsMonthTotal[wsIndex - 1] = fitPic(wsBalance, 9);
  logger.info(`SALDO CUENTA ${fmtPic(wsAccountId, 8, 0)}: ${fmtPic(wsBalance, 9, 2, true)}`);
  clientesEstado = fileClose("CLIENTES", true);
}

function errorExit() {
  logger.info(`SALDO NEGATIVO EN CUENTA ${fmtPic(wsAccountId, 8, 0)}`);
  wsStatus = "99";
  process.exit(0);
}

export async function main() {
  await mainLogic();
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
