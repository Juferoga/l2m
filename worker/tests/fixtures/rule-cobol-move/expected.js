import { pathToFileURL } from "node:url";

const logger = console;

let wsTotal = 0;
let wsCount = 0;
let wsStatus = "";

export function main() {
  wsTotal = 0;
  wsCount = 0;
  wsStatus = "ACTIVO";
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
