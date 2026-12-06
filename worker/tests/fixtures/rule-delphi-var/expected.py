import logging
from decimal import Decimal

logger = logging.getLogger(__name__)

MAX_ITEMS = 10

count = 0
price = Decimal(0)
name = ""
active = False


def main():
    pass


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
