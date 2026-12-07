import logging

logger = logging.getLogger(__name__)

ws_name = ""
ws_balance = ""


def main():
    logger.info("CLIENTE: %s SALDO: %s", ws_name, ws_balance)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
