import logging
from decimal import ROUND_DOWN, ROUND_HALF_UP, Decimal, localcontext

logger = logging.getLogger(__name__)

localcontext_value = 5
dec_div_value = 5
ws_amt = Decimal("10.25")
ws_t = Decimal(0)


def main_para():
    global ws_t
    with localcontext(prec=80):
        ws_t = fit_pic(dec_div(ws_amt, 7, 40).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP), 7)
        logger.info("%s%s%s", format_pic(ws_t, 7, 2), format_pic(localcontext_value, 4, 0), format_pic(dec_div_value, 4, 0))


def main():
    main_para()


def dec_div(left, right, scale):
    with localcontext(prec=scale + 40, rounding=ROUND_DOWN):
        return (Decimal(left) / right).quantize(Decimal(1).scaleb(-scale))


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
