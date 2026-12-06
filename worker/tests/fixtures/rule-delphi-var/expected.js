import { pathToFileURL } from "node:url";

const logger = console;

const MAX_ITEMS = 10;

let count = 0;
let price = 0n;
let name = "";
let active = false;

export function main() {
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
