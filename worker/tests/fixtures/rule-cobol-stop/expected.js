import { pathToFileURL } from "node:url";

const logger = console;

let wsError = 0;

export function main() {
  if (wsError > 0) {
    logger.info("ERROR");
    return;
  }
  logger.info("OK");
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
