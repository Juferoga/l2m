import logging

logger = logging.getLogger(__name__)

ws_error = 0


def main():
    if ws_error > 0:
        logger.info("ERROR")
        return
    logger.info("OK")


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
