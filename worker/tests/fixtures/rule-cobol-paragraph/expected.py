import logging

logger = logging.getLogger(__name__)

ws_total = 0


def main_para():
    init_para()


def init_para():
    global ws_total
    ws_total = 0


def main():
    main_para()


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
