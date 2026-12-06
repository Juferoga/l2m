import { pathToFileURL } from "node:url";

const logger = console;

let wsTotal = 0;

function mainPara() {
  initPara();
}

function initPara() {
  wsTotal = 0;
}

export function main() {
  mainPara();
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
