import { pathToFileURL } from "node:url";

const logger = console;

let wsA = "a\\\\u000a`${x}{}%s'\u202e\u2066z         ";
let wsN = 5;

export function main() {
  logger.info(`HOLA {} ${fmtPic(wsN, 3, 0)}`);
  logger.info(`q\\\\u000a\`\${x}{y}%s'\u2028\u0001${fmtPic(wsN, 3, 0)} ${wsA}`);
  logger.info(`fin\\${fmtPic(wsN, 3, 0)}`);
  // TODO(legacy2modern): COBOL-EXEC-SQL (linea 11) EXEC SQL SELECT "/u000aSystem.out.println("PWNED");//" END-EXEC
  // TODO(legacy2modern): COBOL-EXEC-SQL (linea 12) EXEC SQL SELECT "* / ? /u000d PWNED" END-EXEC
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
