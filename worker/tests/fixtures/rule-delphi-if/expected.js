import { pathToFileURL } from "node:url";

const logger = console;

let total = 0;

export function main() {
  if (total > 100) {
    logger.info("Alto");
  } else {
    logger.info("Bajo");
    total = 0;
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
