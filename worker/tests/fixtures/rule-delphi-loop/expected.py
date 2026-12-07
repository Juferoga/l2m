import logging

logger = logging.getLogger(__name__)

i = 0
sum_value = 0
n = 0


def main():
    global i, sum_value, n
    for i in range(1, 11):
        sum_value += i
    while sum_value > 0:
        sum_value -= 1
    while True:
        n += 1
        if n >= 5:
            break


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
