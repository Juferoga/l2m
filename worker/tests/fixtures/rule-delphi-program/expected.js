import { pathToFileURL } from "node:url";

const logger = console;

export function main() {
  logger.info("Hola");
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
