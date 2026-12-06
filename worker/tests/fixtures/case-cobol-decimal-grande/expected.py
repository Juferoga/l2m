import logging
from decimal import ROUND_DOWN, ROUND_HALF_UP, Decimal, localcontext

logger = logging.getLogger(__name__)

ws_capital = Decimal("987654321012345.67")
ws_tasa = Decimal("0.123457")
ws_interes = Decimal(0)
ws_interes_t = Decimal(0)
ws_cuota = Decimal(0)
ws_parte = Decimal(0)
ws_factor = Decimal("1.07")
ws_saldo = Decimal(0)
ws_total = Decimal(0)


def main():
    global ws_interes, ws_interes_t, ws_cuota, ws_parte, ws_saldo, ws_total
    with localcontext(prec=156):
        ws_interes = fit_pic((ws_capital * ws_tasa).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP), 15)
        logger.info("INTERES: %s", format_pic(ws_interes, 15, 2))
        ws_interes_t = fit_pic((ws_capital * ws_tasa).quantize(Decimal("0.01"), rounding=ROUND_DOWN), 15)
        logger.info("INTERES TRUNCADO: %s", format_pic(ws_interes_t, 15, 2))
        ws_cuota = fit_pic(dec_div(dec_div(dec_div(ws_capital, 7, 40), 3, 78), 11, 116).quantize(Decimal("0.0001"), rounding=ROUND_HALF_UP), 13)
        logger.info("CUOTA: %s", format_pic(ws_cuota, 13, 4))
        ws_cuota = fit_pic(dec_div(dec_div(ws_capital, ws_factor, 38), 12, 76).quantize(Decimal("0.0001"), rounding=ROUND_DOWN), 13)
        logger.info("CUOTA TRUNCADA: %s", format_pic(ws_cuota, 13, 4))
        ws_parte = fit_pic(dec_div(dec_div(ws_capital, 3, 40) * 7, 11, 78).quantize(Decimal("0.0001"), rounding=ROUND_HALF_UP), 13)
        logger.info("PARTE: %s", format_pic(ws_parte, 13, 4))
        ws_parte = fit_pic(dec_div(dec_div(dec_div(ws_interes, Decimal("0.9"), 39), Decimal("1.5"), 76), 360, 114).quantize(Decimal("0.0001"), rounding=ROUND_DOWN), 13)
        logger.info("PARTE DIARIA: %s", format_pic(ws_parte, 13, 4))
        ws_saldo = ws_interes - ws_capital
        logger.info("SALDO: %s", format_pic(ws_saldo, 15, 2, signed=True))
        ws_total = fit_pic((ws_capital * ws_tasa * ws_factor + ws_capital).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP), 16)
        logger.info("TOTAL: %s", format_pic(ws_total, 16, 2))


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
