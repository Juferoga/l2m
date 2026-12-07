import { pathToFileURL } from "node:url";

const logger = console;

export function square(x) {
  return x * x;
}

export function show(value) {
  logger.info(value);
}

export function main() {
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
