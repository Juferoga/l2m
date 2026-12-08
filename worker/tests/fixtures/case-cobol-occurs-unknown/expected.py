import logging
import sys
from decimal import Decimal

logger = logging.getLogger(__name__)

# TODO(legacy2modern): COBOL-OCCURS (linea 8) 10 WS-CELL PIC 9(4) OCCURS 4 TIMES.

ws_n = 3
ws_value = [0] * 10
ws_text = "ABC       "
ws_out = "                    "
l2m_texto = ""
l2m_posicion = 0
l2m_largo = 0


def main():
    global ws_value, ws_text, ws_out, l2m_texto, l2m_posicion, l2m_largo
    # TODO(legacy2modern): COBOL-OCCURS (linea 14) MOVE 1 TO WS-CELL ( 1 2 )
    ws_value[1] = 7
    ws_text = sys.stdin.readline().removesuffix("\n").removesuffix("\r")[:10].ljust(10)
    l2m_texto = ""
    l2m_posicion = ws_text.find(" ") + 1
    if l2m_posicion > 0:
        l2m_texto += ws_text[0:l2m_posicion - 1]
    else:
        l2m_texto += ws_text
    l2m_largo = len(l2m_texto)
    if l2m_largo > 20:
        l2m_largo = 20
    ws_out = l2m_texto[0:l2m_largo] + ws_out[l2m_largo:l2m_largo + (20 - l2m_largo)]
    ws_out = ws_text[0:2][:20].ljust(20)
    logger.info("%s %s", ws_text.upper(), format_pic(ws_value[1], 4, 0))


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
