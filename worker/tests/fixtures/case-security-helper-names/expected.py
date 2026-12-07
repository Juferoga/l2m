import logging
from decimal import ROUND_DOWN, ROUND_HALF_UP, Decimal, localcontext

logger = logging.getLogger(__name__)

round_div = 5
fmt_pic = 6
fit_pic_value = 6
format_scaled = 6
round_half_even = 6
scale_float = 6
dec_add = 6
pow10 = 6
big = 6
strconv = 6
strings = 6
self = 6
locale = 6
decimal = 6
round_half_even_x = 6
ws_amt = Decimal("10.25")
ws_ed = ""
ws_t = Decimal(0)


def editar_ws_ed(valor: Decimal) -> str:
    digitos = ""
    result = ""
    digitos = format_pic(valor, 4, 2)
    result = ""
    if digitos[0:1] == "0":
        result += " "
    else:
        result += digitos[0:1]
    if digitos[0:1] == "0":
        result += " "
    else:
        result += ","
    if digitos[0:2] == "00":
        result += " "
    else:
        result += digitos[1:2]
    if digitos[0:3] == "000":
        result += " "
    else:
        result += digitos[2:3]
    result += digitos[3:4]
    result += "."
    result += digitos[5:6]
    result += digitos[6:7]
    return result


def main_para():
    global round_div, ws_ed, ws_t
    with localcontext(prec=80):
        ws_t = fit_pic(dec_div(ws_amt, 3, 40).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP), 7)
        ws_t = fit_pic(dec_div(ws_amt, 7, 40).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP), 7)
        ws_ed = editar_ws_ed(ws_amt)
        round_div = fit_pic(round_div + fmt_pic + fit_pic_value + big + format_scaled + scale_float + dec_add + pow10 + strconv + strings + self + locale + decimal + round_half_even, 4)
        logger.info("%s %s %s", ws_ed, format_pic(ws_t, 7, 2), format_pic(round_div, 4, 0))
        round_div_p()
        fmt_pic_p()


def round_div_p():
    logger.info("P1")


def fmt_pic_p():
    logger.info("P2")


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
