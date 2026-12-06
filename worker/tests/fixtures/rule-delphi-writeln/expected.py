import logging

logger = logging.getLogger(__name__)

total = ""


def main():
    logger.info("Total: %s", total)
    logger.info("Listo")


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
