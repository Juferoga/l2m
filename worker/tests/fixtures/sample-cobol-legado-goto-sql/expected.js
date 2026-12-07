import { pathToFileURL } from "node:url";

const logger = console;

// TODO(legacy2modern): COBOL-REDEFINES (linea 15) 01 WS-BALANCE-TEXT REDEFINES WS-BALANCE PIC X(11).
// TODO(legacy2modern): COBOL-COPY (linea 12) COPY PARAMETROS.
// TODO(legacy2modern): COBOL-FILE-IO (linea 9) FD CLIENTES.

let regCliente = "                                                                                ";
let wsAccountId = 12345678;
let wsBalance = 0n;
let wsMonthTotal = new Array(12).fill(0n);
let wsIndex = 1;
let wsStatus = "00";
let sqlcode = 0;

let db = null;
let sqlResult = null;

export function useDb(connection) {
  db = connection;
}

async function mainLogic() {
  // TODO(legacy2modern): COBOL-FILE-IO (linea 22) OPEN INPUT CLIENTES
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
  // TODO(legacy2modern): COBOL-FILE-IO (linea 32) CLOSE CLIENTES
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

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  await main();
}
