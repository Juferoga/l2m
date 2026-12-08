import * as nodeFs from "node:fs";
import { pathToFileURL } from "node:url";

const logger = console;

// TODO(legacy2modern): COBOL-OCCURS (linea 8) 10 WS-CELL PIC 9(4) OCCURS 4 TIMES.

let wsN = 3;
let wsValue = new Array(10).fill(0);
let wsText = "ABC       ";
let wsOut = "                    ";
let l2mTexto = "";
let l2mPosicion = 0;
let l2mLargo = 0;

export function main() {
  // TODO(legacy2modern): COBOL-OCCURS (linea 14) MOVE 1 TO WS-CELL ( 1 2 )
  wsValue[1] = 7;
  wsText = acceptLine().slice(0, 10).padEnd(10);
  l2mTexto = "";
  l2mPosicion = wsText.indexOf(" ") + 1;
  if (l2mPosicion > 0) {
    l2mTexto += wsText.slice(0, l2mPosicion - 1);
  } else {
    l2mTexto += wsText;
  }
  l2mLargo = l2mTexto.length;
  if (l2mLargo > 20) {
    l2mLargo = 20;
  }
  wsOut = l2mTexto.slice(0, l2mLargo) + wsOut.slice(l2mLargo, l2mLargo + (20 - l2mLargo));
  wsOut = wsText.slice(0, 2).slice(0, 20).padEnd(20);
  logger.info(`${wsText.toUpperCase()} ${fmtPic(wsValue[1], 4, 0)}`);
}

function acceptLine() {
  const byte = Buffer.alloc(1);
  const bytes = [];
  while (nodeFs.readSync(0, byte, 0, 1, null) !== 0 && byte[0] !== 10) {
    bytes.push(byte[0]);
  }
  if (bytes.at(-1) === 13) {
    bytes.pop();
  }
  return Buffer.from(bytes).toString("utf8");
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
