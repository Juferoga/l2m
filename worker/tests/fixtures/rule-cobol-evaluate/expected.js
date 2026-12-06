import { pathToFileURL } from "node:url";

const logger = console;

let wsCode = 0;

export function main() {
  if (wsCode === 1) {
    logger.info("ALTA");
  } else if (wsCode >= 2 && wsCode <= 4) {
    logger.info("MEDIA");
  } else {
    logger.info("BAJA");
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
