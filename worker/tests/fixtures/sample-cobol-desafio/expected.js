import { pathToFileURL } from "node:url";

const logger = console;

let amount = 0;

export function main() {
  if (amount > 0) {
    logger.info("VALID");
  } else {
    logger.info("INVALID");
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
