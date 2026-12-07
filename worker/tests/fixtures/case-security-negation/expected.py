import logging
from decimal import Decimal

logger = logging.getLogger(__name__)

ws_a = 0
ws_b = 10
ws_c = 0.0
ws_d = 3


def main_para():
    global ws_a, ws_c
    ws_a = -(-ws_b)
    ws_a = -(-ws_b)
    ws_c = -(-ws_d)
    logger.info("%s %s", format_pic(ws_a, 4, 0, signed=True), format_pic(ws_b, 4, 0, signed=True))
    if ws_c == ws_d:
        logger.info("C OK")


def main():
    main_para()


def format_pic(value, digits, scale, signed=False):
    scaled = int(Decimal(value).scaleb(scale))
    text = str(abs(scaled)).zfill(digits + scale)[-(digits + scale):]
    if scale:
        text = f"{text[:digits]}.{text[digits:]}"
    if signed:
        return ("-" if scaled < 0 else "+") + text
    return text


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
