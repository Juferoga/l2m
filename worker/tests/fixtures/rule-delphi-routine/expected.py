import logging

logger = logging.getLogger(__name__)


def square(x: int) -> int:
    return x * x


def show(value: int):
    logger.info("%s", value)


def main():
    pass


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
