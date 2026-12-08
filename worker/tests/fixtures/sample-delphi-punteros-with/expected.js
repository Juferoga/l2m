import { pathToFileURL } from "node:url";

const logger = console;

// TODO(legacy2modern): DELPHI-POINTER PNode = ^TNode;
// TODO(legacy2modern): DELPHI-POINTER Next : PNode;
// TODO(legacy2modern): DELPHI-POINTER Head : PNode;

let counter = null;
let total = 0;

class Node {
  constructor() {
    this.value = 0;
  }
}

class Counter {
  constructor() {
    this.count = 0;
  }

  increment() {
    this.count++;
  }
}

export function main() {
  total = 0;
  // TODO(legacy2modern): DELPHI-POINTER New(Head)
  // TODO(legacy2modern): DELPHI-POINTER Head^.Value := 42
  // TODO(legacy2modern): DELPHI-WITH with Head^ do Value := Value + 1
  counter = new Counter();
  counter.increment();
  total++;
  // TODO(legacy2modern): DELPHI-ASM asm nop end
  logger.info(`Total: ${total}`);
  // TODO(legacy2modern): DELPHI-POINTER Dispose(Head)
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
