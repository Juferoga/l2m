import { pathToFileURL } from "node:url";

const logger = console;

// TODO(legacy2modern): COBOL-UNKNOWN (linea 6) 01 WS-ENORME PIC X(70000).
// TODO(legacy2modern): COBOL-OCCURS (linea 8) 05 WS-FILA PIC 9(4) OCCURS 999999999.

let wsLargo = "ABC                                                                                                 ";
let wsItem = new Array(10).fill(0);

function mainPara() {
  // TODO(legacy2modern): COBOL-UNKNOWN (linea 13) MOVE "XYZ" TO WS-ENORME
  // TODO(legacy2modern): COBOL-OCCURS (linea 14) MOVE 1 TO WS-FILA ( 1 )
  wsItem[0] = 2;
  logger.info(`[${wsLargo}]`);
  logger.info(fmtPic(wsItem[0], 4, 0));
}

export function main() {
  mainPara();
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
