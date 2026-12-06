import { pathToFileURL } from "node:url";

const logger = console;

let msg = "";
let total = 0;
let line = "";
let name = "";
let age = 0;

export function main() {
  msg = `Total: ${total} items`;
  line = `${name} tiene ${age} años`;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
