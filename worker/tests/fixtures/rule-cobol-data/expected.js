import { pathToFileURL } from "node:url";

const logger = console;

let wsCount = 0;
let wsRate = 15n;
let wsName = "SIN NOMBRE                    ";
let wsFlag = "N";

export function main() {
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
