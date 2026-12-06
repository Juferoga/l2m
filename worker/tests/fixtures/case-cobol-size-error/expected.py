import logging
from decimal import ROUND_DOWN, ROUND_HALF_UP, Decimal

logger = logging.getLogger(__name__)

a = 999
b = 0
c = Decimal(0)
d = Decimal(0)
n = 12345


def main():
    global a, b, c, d
    a = fit_pic(a + 1, 3)
    logger.info("A %s", format_pic(a, 3, 0))
    a = fit_pic(1005, 3)
    logger.info("A %s", format_pic(a, 3, 0))
    a = fit_pic(-7, 3)
    logger.info("A %s", format_pic(a, 3, 0))
    b = fit_pic(-1234, 3, signed=True)
    logger.info("B %s", format_pic(b, 3, 0, signed=True))
    c = fit_pic(Decimal("12345.678").quantize(Decimal("0.01"), rounding=ROUND_DOWN), 3)
    logger.info("C %s", format_pic(c, 3, 2))
    c = fit_pic(Decimal("12345.678").quantize(Decimal("0.01"), rounding=ROUND_HALF_UP), 3)
    logger.info("C %s", format_pic(c, 3, 2))
    d = fit_pic((0 - Decimal("99999.995")).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP), 3, signed=True)
    logger.info("D %s", format_pic(d, 3, 2, signed=True))
    a = fit_pic(n, 3)
    logger.info("A %s", format_pic(a, 3, 0))
    a = fit_pic(-5, 3)
    logger.info("A %s", format_pic(a, 3, 0))
    a = 7
    if 1000 + a < 1000 and 1000 + a > -1000:
        a = fit_pic(1000 + a, 3)
        logger.info("OK %s", format_pic(a, 3, 0))
    else:
        logger.info("SIZE ERROR %s", format_pic(a, 3, 0))
    if 1 + a < 1000 and 1 + a > -1000:
        a = fit_pic(1 + a, 3)
        logger.info("OK %s", format_pic(a, 3, 0))
    else:
        logger.info("SIZE ERROR %s", format_pic(a, 3, 0))
    if a + 995 < 1000 and a + 995 > -1000:
        a = fit_pic(a + 995, 3)
    else:
        logger.info("SIZE ERROR %s", format_pic(a, 3, 0))
    if Decimal("999.995") < Decimal("999.995") and Decimal("999.995") > -Decimal("999.995"):
        c = fit_pic(Decimal("999.995").quantize(Decimal("0.01"), rounding=ROUND_HALF_UP), 3)
    else:
        logger.info("SIZE ERROR C %s", format_pic(c, 3, 2))
    if Decimal("999.995") < 1000 and Decimal("999.995") > -1000:
        c = fit_pic(Decimal("999.995").quantize(Decimal("0.01"), rounding=ROUND_DOWN), 3)
        logger.info("OK C %s", format_pic(c, 3, 2))
    else:
        logger.info("SIZE ERROR C %s", format_pic(c, 3, 2))
    if -5 < 1000 and -5 > -1000:
        a = fit_pic(-5, 3)
        logger.info("OK NEG %s", format_pic(a, 3, 0))
    else:
        logger.info("SIZE ERROR NEG %s", format_pic(a, 3, 0))
    logger.info("DIV0 %s", format_pic(a, 3, 0))


def fit_pic(value, digits, signed=False):
    kept = abs(value) % 10**digits
    return -kept if signed and value < 0 else kept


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
