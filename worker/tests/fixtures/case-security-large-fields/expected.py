import logging
from decimal import Decimal

logger = logging.getLogger(__name__)

# TODO(legacy2modern): COBOL-UNKNOWN (linea 6) 01 WS-ENORME PIC X(70000).
# TODO(legacy2modern): COBOL-OCCURS (linea 8) 05 WS-FILA PIC 9(4) OCCURS 999999999.

ws_largo = "ABC                                                                                                 "
ws_item = [0] * 10


def main_para():
    global ws_item
    # TODO(legacy2modern): COBOL-UNKNOWN (linea 13) MOVE "XYZ" TO WS-ENORME
    # TODO(legacy2modern): COBOL-OCCURS (linea 14) MOVE 1 TO WS-FILA ( 1 )
    ws_item[0] = 2
    logger.info("[%s]", ws_largo)
    logger.info("%s", format_pic(ws_item[0], 4, 0))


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
