import logging
from decimal import Decimal

logger = logging.getLogger(__name__)

ws_id = 1
ws_sql = "                                                                                "
sqlcode = 0


def main():
    # TODO(legacy2modern): COBOL-EXEC-SQL (linea 8) EXEC SQL WHENEVER SQLERROR GO TO FALLO END-EXEC
    # TODO(legacy2modern): COBOL-EXEC-SQL (linea 9)
    #   EXEC SQL
    #       PREPARE S1 FROM :WS-SQL
    #   END-EXEC
    # TODO(legacy2modern): COBOL-EXEC-SQL (linea 12)
    #   EXEC SQL
    #       SELECT A.ID, '* / ${x} /u000a ? fin'
    #         FROM CUENTAS A
    #        WHERE A.ID = 1
    #          AND A.NOTA = 'sin INTO: queda como TODO'
    #   END-EXEC
    # TODO(legacy2modern): COBOL-EXEC-SQL (linea 18)
    #   EXEC SQL
    #       SELECT
    #           COLUMNA_01,
    #           COLUMNA_02,
    #           COLUMNA_03,
    #           COLUMNA_04,
    #           COLUMNA_05,
    #           COLUMNA_06,
    #           COLUMNA_07,
    #           COLUMNA_08,
    #           COLUMNA_09,
    #           COLUMNA_10,
    #           COLUMNA_11,
    #           COLUMNA_12,
    #           COLUMNA_13,
    #           COLUMNA_14,
    #           COLUMNA_15,
    #           COLUMNA_16,
    #           COLUMNA_17,
    #           COLUMNA_18,
    #           COLUMNA_19,
    #           COLUMNA_20,
    #           COLUMNA_21,
    #           COLUMNA_22,
    #           COLUMNA_23,
    #           COLUMNA_24,
    #           COLUMNA_25,
    #           COLUMNA_26,
    #           COLUMNA_27,
    #           COLUMNA_28,
    #           COLUMNA_29,
    #           COLUMNA_30,
    #           COLUMNA_31,
    #           COLUMNA_32,
    #           COLUMNA_33,
    #           COLUMNA_34,
    #           COLUMNA_35,
    #           COLUMNA_36,
    #           COLUMNA_37,
    #           COLUMNA_38,
    #   ... (16 lineas mas, ver fuente linea 18)
    logger.info("%s", format_pic(ws_id, 6, 0))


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
