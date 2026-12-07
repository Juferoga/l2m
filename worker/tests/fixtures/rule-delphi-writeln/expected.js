import { pathToFileURL } from "node:url";

const logger = console;

let total = "";

export function main() {
  logger.info(`Total: ${total}`);
  logger.info("Listo");
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
