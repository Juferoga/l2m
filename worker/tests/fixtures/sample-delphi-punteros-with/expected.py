import logging

logger = logging.getLogger(__name__)

# TODO(legacy2modern): DELPHI-POINTER PNode = ^TNode;
# TODO(legacy2modern): DELPHI-POINTER Next : PNode;
# TODO(legacy2modern): DELPHI-POINTER Head : PNode;

counter = None
total = 0


class Node:
    def __init__(self):
        self.value = 0


class Counter:
    def __init__(self):
        self.count = 0

    def increment(self):
        self.count = self.count + 1


def main():
    global counter, total
    total = 0
    # TODO(legacy2modern): DELPHI-POINTER New(Head)
    # TODO(legacy2modern): DELPHI-POINTER Head^.Value := 42
    # TODO(legacy2modern): DELPHI-WITH with Head^ do Value := Value + 1
    counter = Counter()
    counter.increment()
    total += 1
    # TODO(legacy2modern): DELPHI-ASM asm nop end
    logger.info("Total: %s", total)
    # TODO(legacy2modern): DELPHI-POINTER Dispose(Head)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
