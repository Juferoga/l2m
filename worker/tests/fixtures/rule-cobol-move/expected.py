import logging

logger = logging.getLogger(__name__)

ws_total = 0
ws_count = 0
ws_status = ""


def main():
    global ws_total, ws_count, ws_status
    ws_total = 0
    ws_count = 0
    ws_status = "ACTIVO"


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
