import { pathToFileURL } from "node:url";

const logger = console;

let code = 0;

export function main() {
  if (code === 1) {
    logger.info("Uno");
  } else if (code === 2 || code === 3) {
    logger.info("Dos o tres");
  } else if (code >= 4 && code <= 9) {
    logger.info("Varios");
  } else {
    logger.info("Otro");
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
