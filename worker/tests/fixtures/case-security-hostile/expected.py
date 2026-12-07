import logging
from decimal import Decimal

logger = logging.getLogger(__name__)

ws_a = "a\\\\u000a`${x}{}%s'\u202e\u2066z         "
ws_n = 5


def main():
    logger.info("HOLA {} %s", format_pic(ws_n, 3, 0))
    logger.info("q\\\\u000a`${x}{y}%%s'\u2028\u0001%s %s", format_pic(ws_n, 3, 0), ws_a)
    logger.info("fin\\%s", format_pic(ws_n, 3, 0))
    # TODO(legacy2modern): COBOL-EXEC-SQL (linea 11) EXEC SQL SELECT "/u000aSystem.out.println("PWNED");//" END-EXEC
    # TODO(legacy2modern): COBOL-EXEC-SQL (linea 12) EXEC SQL SELECT "* / ? /u000d PWNED" END-EXEC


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
