import logging

logger = logging.getLogger(__name__)

a = 0
b = 0
x = 0.0
y = 0.0


def main():
    global a, b, x, y
    b = 10
    y = 3.0
    a = -(-b)
    x = -(-y)
    a -= -b
    logger.info("%s %s", a, b)
    if x == y:
        logger.info("X OK")


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
