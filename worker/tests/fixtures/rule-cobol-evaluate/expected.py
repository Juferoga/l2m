import logging

logger = logging.getLogger(__name__)

ws_code = 0


def main():
    if ws_code == 1:
        logger.info("ALTA")
    elif ws_code >= 2 and ws_code <= 4:
        logger.info("MEDIA")
    else:
        logger.info("BAJA")


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
