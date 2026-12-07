import logging
from decimal import Decimal

logger = logging.getLogger(__name__)

ws_i = 0
ws_pendientes = 0
ws_estado = ["P"] * 7
ws_codigo = ["AB  "] * 7
ws_cant = [5] * 7
ws_precio = [Decimal("-1.25")] * 7
ws_nota = [0] * 7
ws_digito = [3] * 5


def main():
    global ws_i, ws_pendientes
    for ws_i in range(1, 8):
        if ws_estado[ws_i - 1] == "P":
            ws_pendientes = fit_pic(ws_pendientes + 1, 1)
    logger.info("%s %s%s", format_pic(ws_pendientes, 1, 0), ws_codigo[0], format_pic(ws_cant[1], 3, 0))
    logger.info("%s %s %s", format_pic(ws_precio[2], 3, 2, signed=True), format_pic(ws_nota[3], 2, 0), format_pic(ws_digito[4], 1, 0))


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
