import logging
from decimal import Decimal

logger = logging.getLogger(__name__)

ws_total_amount = Decimal(0)
ws_price = 0
ws_qty = 0


def main():
    global ws_total_amount
    ws_total_amount = Decimal(ws_price * ws_qty)
    if ws_total_amount > Decimal("1000.50"):
        logger.info("DESCUENTO")
        ws_total_amount -= 50
    logger.info("TOTAL: %s", ws_total_amount)


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
