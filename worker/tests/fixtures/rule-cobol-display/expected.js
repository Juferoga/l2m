import { pathToFileURL } from "node:url";

const logger = console;

let wsName = "";
let wsBalance = "";

export function main() {
  logger.info(`CLIENTE: ${wsName} SALDO: ${wsBalance}`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
