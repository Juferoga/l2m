import logging
from decimal import ROUND_DOWN, ROUND_HALF_UP, Decimal, localcontext

logger = logging.getLogger(__name__)

ws_a = 10
ws_b = 3
ws_q = 0
ws_r = 0
ws_avg = Decimal(0)
ws_name = "                    "
ws_flag = "N"
ws_item = [0] * 5
ws_i = 0
ws_count = 0
ws_code = "B1"


def main_para() -> int:
    global ws_a, ws_q, ws_r, ws_avg, ws_name, ws_flag, ws_item, ws_i, ws_count
    with localcontext(prec=78):
        ws_q = fit_pic(ws_a // ws_b, 5)
        ws_r = fit_pic(ws_a - ws_q * ws_b, 5)
        ws_avg = fit_pic(dec_div(ws_a, ws_b, 38).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP), 5)
        ws_a = fit_pic(ws_a * 2, 5, signed=True)
        ws_count = fit_pic(ws_count + 3, 3)
        ws_count = fit_pic(ws_count - 1, 3)
        ws_avg = fit_pic(dec_div(ws_a + ws_b, 2, 38).quantize(Decimal("0.01"), rounding=ROUND_DOWN), 5)
        ws_name = "ANA                 "
        ws_flag = "Y"
        if ws_flag == "Y" and ws_a > 5 or ws_b == 3:
            logger.info("SI %s", ws_name)
        if ws_a != 0 and ws_flag != "N":
            logger.info("A=%s", format_pic(ws_a, 5, 0, signed=True))
        for ws_i in range(1, 6):
            ws_item[ws_i - 1] = ws_i
            ws_count = fit_pic(ws_count + ws_item[ws_i - 1], 3)
        for _ in range(3):
            logger.info("VUELTA")
        while ws_count >= 10:
            ws_count = fit_pic(ws_count - 10, 3)
        if ws_a > 100:
            logger.info("GRANDE")
        elif ws_a > 10 and ws_b < 5:
            logger.info("MEDIO")
        else:
            logger.info("PEQUENO")
        match ws_code:
            case "A1" | "B1":
                logger.info("CODIGO AB")
        if ws_name.isdigit():
            logger.info("NUMERICO")
        ws_name = "                    "
        ws_count = 0
        flujo(1, 2)
        logger.info("FIN %s", format_pic(ws_count, 3, 0))
        return -2


def sub_para() -> int:
    if ws_count > 0:
        return 2
    logger.info("SUB")
    return -1


def sub_exit() -> int:
    return -1


def flujo(inicio: int, fin: int):
    actual = 0
    siguiente = 0
    actual = inicio
    while actual >= 0:
        siguiente = -1
        match actual:
            case 0:
                siguiente = main_para()
            case 1:
                siguiente = sub_para()
            case 2:
                siguiente = sub_exit()
        if siguiente == -2:
            return
        elif siguiente >= 0:
            actual = siguiente
        elif actual == fin or actual >= 2:
            return
        else:
            actual += 1


def main():
    flujo(0, 2)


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
