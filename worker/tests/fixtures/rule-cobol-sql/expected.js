import { pathToFileURL } from "node:url";

const logger = console;

let wsId = 1001;
let wsNombre = "                    ";
let wsSaldo = 0n;
let sqlcode = 0;

let db = null;
let sqlResult = null;

export function useDb(connection) {
  db = connection;
}

export async function main() {
  sqlResult = await sqlQuery("SELECT NOMBRE, SALDO FROM CLIENTES WHERE ID = ?", [wsId]);
  sqlcode = sqlResult.code;
  if (sqlResult.code === 0) {
    wsNombre = sqlText(sqlResult.row[0], 20);
    wsSaldo = sqlScaled(sqlResult.row[1], 2);
  }
  if (sqlcode === 100) {
    logger.info("NO EXISTE");
  } else {
    wsSaldo = fitPic(wsSaldo + 10_00n, 9, true);
    sqlResult = await sqlUpdate("UPDATE CLIENTES SET SALDO = ? WHERE ID = ?", [formatScaled(wsSaldo, 2), wsId]);
    sqlcode = sqlResult.code;
    sqlResult = await sqlCommand("COMMIT");
    sqlcode = sqlResult.code;
  }
}

function fitPic(value, width, signed = false) {
  const limit = 10n ** BigInt(width);
  const kept = value % limit;
  return signed || kept >= 0n ? kept : -kept;
}

function formatScaled(value, scale) {
  const sign = value < 0n ? "-" : "";
  const digits = (value < 0n ? -value : value).toString().padStart(scale + 1, "0");
  if (scale === 0) {
    return sign + digits;
  }
  return `${sign}${digits.slice(0, -scale)}.${digits.slice(-scale)}`;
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
