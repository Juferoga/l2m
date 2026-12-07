import { pathToFileURL } from "node:url";

const logger = console;

let i = 0;
let sum = 0;
let n = 0;

export function main() {
  for (i = 1; i <= 10; i++) {
    sum += i;
  }
  while (sum > 0) {
    sum--;
  }
  do {
    n++;
  } while (n < 5);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
