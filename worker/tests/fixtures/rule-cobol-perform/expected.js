import { pathToFileURL } from "node:url";

const logger = console;

let wsI = 0;
let wsSum = 0;

function showSum() {
  logger.info(wsSum);
}

export function main() {
  for (wsI = 1; wsI <= 10; wsI++) {
    wsSum += wsI;
  }
  for (let i = 0; i < 3; i++) {
    showSum();
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
