import logging

logger = logging.getLogger(__name__)

msg = ""
total = 0
line = ""
name = ""
age = 0


def main():
    global msg, line
    msg = f"Total: {total} items"
    line = f"{name} tiene {age} años"


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
