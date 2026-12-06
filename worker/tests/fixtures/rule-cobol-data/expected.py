import logging
from decimal import Decimal

logger = logging.getLogger(__name__)

ws_count = 0
ws_rate = Decimal("0.015")
ws_name = "SIN NOMBRE                    "
ws_flag = "N"


def main():
    pass


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
