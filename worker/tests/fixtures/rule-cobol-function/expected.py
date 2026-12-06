import datetime
import logging
from decimal import Decimal

logger = logging.getLogger(__name__)

ws_nombre = "  ana ruiz  "
ws_texto = "            "
ws_a = -17
ws_resto = 0
ws_fecha = "        "


def main():
    global ws_texto, ws_resto, ws_fecha
    ws_texto = ws_nombre.strip().upper()[:12].ljust(12)
    ws_resto = fit_pic((ws_a % 5 + 5) % 5, 4, signed=True)
    ws_fecha = current_date()[0:8][:8].ljust(8)
    logger.info("%s %s", ws_texto, format_pic(ws_resto, 4, 0, signed=True))


def fit_pic(value, digits, signed=False):
    kept = abs(value) % 10**digits
    return -kept if signed and value < 0 else kept


def current_date():
    now = datetime.datetime.now().astimezone()
    hundredths = f"{now.microsecond // 10000:02d}"
    return now.strftime("%Y%m%d%H%M%S") + hundredths + now.strftime("%z")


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
