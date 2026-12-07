import logging

logger = logging.getLogger(__name__)


def main():
    logger.info("Hola")


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
