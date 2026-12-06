import { pathToFileURL } from "node:url";

const logger = console;

let total = 0;
let price = 0;
let qty = 0;
let count = 0;

export function main() {
  total = price * qty;
  count++;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
