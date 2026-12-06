import { pathToFileURL } from "node:url";

const logger = console;

let wsCount = 0;
let wsTotal = 0;
let wsPrice = 0;
let wsQty = 0;
let wsHalf = 0;

export function main() {
  wsCount++;
  wsTotal = wsPrice * wsQty;
  wsHalf = Math.trunc(wsTotal / 2);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
