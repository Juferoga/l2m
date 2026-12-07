import logging

logger = logging.getLogger(__name__)

ws_i = 0
ws_sum = 0


def show_sum():
    logger.info("%s", ws_sum)


def main():
    global ws_i, ws_sum
    for ws_i in range(1, 11):
        ws_sum += ws_i
    for _ in range(3):
        show_sum()


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
