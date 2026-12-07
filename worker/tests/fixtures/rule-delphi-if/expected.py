import logging

logger = logging.getLogger(__name__)

total = 0


def main():
    global total
    if total > 100:
        logger.info("Alto")
    else:
        logger.info("Bajo")
        total = 0


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
