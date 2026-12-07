import { pathToFileURL } from "node:url";

const logger = console;

let wsId = 1;
let wsSql = "                                                                                ";
let sqlcode = 0;

export function main() {
  // TODO(legacy2modern): COBOL-EXEC-SQL (linea 8) EXEC SQL WHENEVER SQLERROR GO TO FALLO END-EXEC
  // TODO(legacy2modern): COBOL-EXEC-SQL (linea 9)
  //   EXEC SQL
  //       PREPARE S1 FROM :WS-SQL
  //   END-EXEC
  // TODO(legacy2modern): COBOL-EXEC-SQL (linea 12)
  //   EXEC SQL
  //       SELECT A.ID, '* / ${x} /u000a ? fin'
  //         FROM CUENTAS A
  //        WHERE A.ID = 1
  //          AND A.NOTA = 'sin INTO: queda como TODO'
  //   END-EXEC
  // TODO(legacy2modern): COBOL-EXEC-SQL (linea 18)
  //   EXEC SQL
  //       SELECT
  //           COLUMNA_01,
  //           COLUMNA_02,
  //           COLUMNA_03,
  //           COLUMNA_04,
  //           COLUMNA_05,
  //           COLUMNA_06,
  //           COLUMNA_07,
  //           COLUMNA_08,
  //           COLUMNA_09,
  //           COLUMNA_10,
  //           COLUMNA_11,
  //           COLUMNA_12,
  //           COLUMNA_13,
  //           COLUMNA_14,
  //           COLUMNA_15,
  //           COLUMNA_16,
  //           COLUMNA_17,
  //           COLUMNA_18,
  //           COLUMNA_19,
  //           COLUMNA_20,
  //           COLUMNA_21,
  //           COLUMNA_22,
  //           COLUMNA_23,
  //           COLUMNA_24,
  //           COLUMNA_25,
  //           COLUMNA_26,
  //           COLUMNA_27,
  //           COLUMNA_28,
  //           COLUMNA_29,
  //           COLUMNA_30,
  //           COLUMNA_31,
  //           COLUMNA_32,
  //           COLUMNA_33,
  //           COLUMNA_34,
  //           COLUMNA_35,
  //           COLUMNA_36,
  //           COLUMNA_37,
  //           COLUMNA_38,
  //   ... (16 lineas mas, ver fuente linea 18)
  logger.info(fmtPic(wsId, 6, 0));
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
