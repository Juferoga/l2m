import logging

logger = logging.getLogger(__name__)

amount = 0


def main():
    if amount > 0:
        logger.info("VALID")
    else:
        logger.info("INVALID")


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
