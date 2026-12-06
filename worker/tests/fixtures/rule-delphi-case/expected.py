import logging

logger = logging.getLogger(__name__)

code = 0


def main():
    if code == 1:
        logger.info("Uno")
    elif code == 2 or code == 3:
        logger.info("Dos o tres")
    elif code >= 4 and code <= 9:
        logger.info("Varios")
    else:
        logger.info("Otro")


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
