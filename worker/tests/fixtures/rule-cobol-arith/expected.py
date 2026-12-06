import logging

logger = logging.getLogger(__name__)

ws_count = 0
ws_total = 0
ws_price = 0
ws_qty = 0
ws_half = 0


def main():
    global ws_count, ws_total, ws_half
    ws_count += 1
    ws_total = ws_price * ws_qty
    ws_half = ws_total // 2


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
