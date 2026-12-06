import { pathToFileURL } from "node:url";

const logger = console;

let wsId = 1001;
let wsNombre = "            ";
let wsSaldo = 0n;
let wsNota = "it's */ ${x} \\u000a \"q\" ";
let wsInd = 0;
let wsFilas = 0;
let sqlcode = 0;

let db = null;
let sqlResult = null;
const sqlCursors = new Map();

export function useDb(connection) {
  db = connection;
}

export async function main() {
  sqlResult = await sqlQuery("SELECT NOMBRE, SALDO FROM CUENTAS WHERE ID = ?", [wsId]);
  sqlcode = sqlResult.code;
  if (sqlResult.code === 0) {
    wsNombre = sqlText(sqlResult.row[0], 12);
    if (sqlResult.row[1] === null) {
      wsInd = -1;
    } else {
      wsInd = 0;
      wsSaldo = sqlScaled(sqlResult.row[1], 2);
    }
  }
  logger.info(`SELECT ${fmtPic(sqlcode, 9, 0, true)} ${wsNombre}|${fmtPic(wsSaldo, 7, 2, true)} ${fmtPic(wsInd, 4, 0, true)}`);
  sqlResult = await sqlQuery("SELECT NOTA FROM CUENTAS WHERE ID = ?", [wsId]);
  sqlcode = sqlResult.code;
  if (sqlResult.code === 0) {
    if (sqlResult.row[0] === null) {
      wsInd = -1;
    } else {
      wsInd = 0;
      wsNota = sqlText(sqlResult.row[0], 24);
    }
  }
  logger.info(`NOTA ${fmtPic(sqlcode, 9, 0, true)} ${fmtPic(wsInd, 4, 0, true)} ${wsNota}`);
  wsSaldo = fitPic(wsSaldo + 100_25n, 9, true);
  sqlResult = await sqlUpdate("UPDATE CUENTAS SET SALDO = ?, NOTA = ? WHERE ID = ? AND NOMBRE <> 'O''Brien */ ${y} \\u000a \"z\"'", [formatScaled(wsSaldo, 2), wsNota, wsId]);
  sqlcode = sqlResult.code;
  logger.info(`UPDATE ${fmtPic(sqlcode, 9, 0, true)}`);
  sqlResult = await sqlUpdate("INSERT INTO MOVIMIENTOS (CUENTA, MONTO, NOTA) VALUES (?, ?, 'abono')", [wsId, formatScaled(wsSaldo, 2)]);
  sqlcode = sqlResult.code;
  logger.info(`INSERT ${fmtPic(sqlcode, 9, 0, true)}`);
  sqlResult = await sqlUpdate("DELETE FROM PENDIENTES WHERE CUENTA = ?", [wsId]);
  sqlcode = sqlResult.code;
  logger.info(`DELETE ${fmtPic(sqlcode, 9, 0, true)}`);
  wsId = 9999;
  sqlResult = await sqlQuery("SELECT NOMBRE FROM CUENTAS WHERE ID = ?", [wsId]);
  sqlcode = sqlResult.code;
  if (sqlResult.code === 0) {
    wsNombre = sqlText(sqlResult.row[0], 12);
  }
  if (sqlcode === 100) {
    logger.info(`NO ENCONTRADO ${fmtPic(wsId, 6, 0)} ${wsNombre}`);
  }
  sqlResult = await sqlOpen("C1", "SELECT ID, SALDO FROM CUENTAS WHERE SALDO > ? ORDER BY ID", [formatScaled(wsSaldo, 2)]);
  sqlcode = sqlResult.code;
  while (sqlcode === 0) {
    sqlResult = sqlFetch("C1");
    sqlcode = sqlResult.code;
    if (sqlResult.code === 0) {
      wsId = sqlInt(sqlResult.row[0]);
      wsSaldo = sqlScaled(sqlResult.row[1], 2);
    }
    if (sqlcode === 0) {
      wsFilas = Number(fitPic(BigInt(wsFilas + 1), 3));
      logger.info(`FILA ${fmtPic(wsId, 6, 0)} ${fmtPic(wsSaldo, 7, 2, true)}`);
    }
  }
  logger.info(`FIN CURSOR ${fmtPic(sqlcode, 9, 0, true)}`);
  sqlResult = sqlClose("C1");
  sqlcode = sqlResult.code;
  sqlResult = await sqlCommand("COMMIT");
  sqlcode = sqlResult.code;
  logger.info(`FILAS ${fmtPic(wsFilas, 3, 0)} ${fmtPic(sqlcode, 9, 0, true)}`);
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

async function sqlOpen(cursor, sql, params) {
  try {
    const { rows } = await db.query(sql, params);
    sqlCursors.set(cursor, { rows, next: 0 });
    return { code: 0, state: "00000", row: null };
  } catch (error) {
    return sqlFailure(error);
  }
}

function sqlFetch(cursor) {
  const open = sqlCursors.get(cursor);
  if (!open) {
    return { code: -501, state: "24501", row: null };
  }
  if (open.next >= open.rows.length) {
    return { code: 100, state: "02000", row: null };
  }
  const row = open.rows[open.next];
  open.next += 1;
  return { code: 0, state: "00000", row };
}

function sqlClose(cursor) {
  if (!sqlCursors.delete(cursor)) {
    return { code: -501, state: "24501", row: null };
  }
  return { code: 0, state: "00000", row: null };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  await main();
}
