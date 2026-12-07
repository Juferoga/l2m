import logging
from decimal import ROUND_DOWN, ROUND_HALF_UP, Decimal, localcontext

logger = logging.getLogger(__name__)

ws_precio_txt = "  1234.56CR "
ws_precio = Decimal(0)
ws_redondo = Decimal(0)
ws_cantidad = 0
ws_rechazos = 0


def main():
    global ws_precio, ws_redondo, ws_cantidad, ws_rechazos
    with localcontext(prec=58):
        if test_numval(ws_precio_txt) != 0:
            ws_rechazos = fit_pic(ws_rechazos + 1, 4)
        else:
            ws_precio = fit_pic(numval(ws_precio_txt).quantize(Decimal("0.01"), rounding=ROUND_DOWN), 7, signed=True)
            ws_redondo = fit_pic((numval(ws_precio_txt) * 2).quantize(Decimal("0.1"), rounding=ROUND_HALF_UP), 7, signed=True)
            ws_cantidad = fit_pic(int(numval(" 42 ")), 4)
        logger.info("%s %s %s", format_pic(ws_precio, 7, 2, signed=True), format_pic(ws_redondo, 7, 1, signed=True), format_pic(ws_cantidad, 4, 0))
        logger.info("RECHAZOS %s", format_pic(ws_rechazos, 4, 0))


def fit_pic(value, digits, signed=False):
    kept = abs(value) % 10**digits
    return -kept if signed and value < 0 else kept


def numval(text):
    text = text.rstrip(" \0")
    digits = ""
    decimals = 0
    point = False
    sign = 0
    for i, ch in enumerate(text):
        if text[i:i + 2].upper() in ("CR", "DB"):
            sign = -1
            break
        if "0" <= ch <= "9":
            if ch == "0" and not digits and not point:
                continue
            digits += ch
            if point:
                decimals += 1
        elif ch in ("+", "-"):
            if not sign:
                sign = -1 if ch == "-" else 1
        elif ch == ".":
            point = True
    if not digits:
        return Decimal(0)
    return Decimal(f"{'-' if sign < 0 else ''}{digits}E-{decimals}")


def test_numval(text):
    size = len(text)
    if size == 0:
        return 1
    n = 0
    sign = False
    while n < size:
        ch = text[n]
        if "0" <= ch <= "9" or ch == ".":
            break
        if ch in ("+", "-"):
            if sign:
                return n + 1
            sign = True
        elif ch != " ":
            return n + 1
        n += 1
    if n == size:
        return size + 1
    digits = 0
    point = False
    space = False
    while n < size:
        ch = text[n]
        if "0" <= ch <= "9":
            digits += 1
            if digits > 38 or space:
                return n + 1
        elif ch == ".":
            if point or space:
                return n + 1
            point = True
            if digits and not "0" <= text[n - 1] <= "9":
                return n + 1
            if not digits and n < size - 1 and not "0" <= text[n + 1] <= "9":
                return n + 2
        elif ch == " ":
            space = True
        elif ch in ("+", "-"):
            if sign:
                return n + 1
            n += 1
            break
        elif ch in ("C", "D"):
            if sign:
                return n + 1
            if n < size - 1 and text[n + 1] == ("R" if ch == "C" else "B"):
                n += 2
                break
            return n + 2
        else:
            return n + 1
        n += 1
    if not digits:
        return size + 1
    for rest in range(n, size):
        if text[rest] != " ":
            return rest + 1
    return 0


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
