import { pathToFileURL } from "node:url";

const logger = console;

let a = 0;
let b = 0;
let x = 0;
let y = 0;

export function main() {
  b = 10;
  y = 3.0;
  a = -(-b);
  x = -(-y);
  a -= -b;
  logger.info(`${a} ${b}`);
  if (x === y) {
    logger.info("X OK");
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
