import logging

logger = logging.getLogger(__name__)

total = 0
price = 0
qty = 0
count = 0


def main():
    global total, count
    total = price * qty
    count += 1


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
