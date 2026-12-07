import logging
import sys
from decimal import ROUND_DOWN, Decimal

logger = logging.getLogger(__name__)

# TODO(legacy2modern): COBOL-REDEFINES (linea 15) 01 WS-BALANCE-TEXT REDEFINES WS-BALANCE PIC X(11).
# TODO(legacy2modern): COBOL-COPY (linea 12) COPY PARAMETROS.
# TODO(legacy2modern): COBOL-FILE-IO (linea 9) FD CLIENTES.

reg_cliente = "                                                                                "
ws_account_id = 12345678
ws_balance = Decimal(0)
ws_month_total = [Decimal(0)] * 12
ws_index = 1
ws_status = "00"
sqlcode = 0

db = None


def use_db(connection):
    global db
    db = connection


def main_logic():
    global ws_balance, ws_month_total, sqlcode
    # TODO(legacy2modern): COBOL-FILE-IO (linea 22) OPEN INPUT CLIENTES
    sql_result = sql_query("SELECT SALDO FROM CUENTAS WHERE ID = ?", [ws_account_id])
    sqlcode = sql_result.code
    if sql_result.code == 0:
        ws_balance = sql_decimal(sql_result.row[0], 2)
    if ws_balance < 0:
        # TODO(legacy2modern): COBOL-GOTO (linea 28) GO TO ERROR-EXIT
        #   sin el salto, el flujo sigue de largo; revisar si corresponde return o break
        pass
    ws_month_total[ws_index - 1] = fit_pic(ws_balance, 7)
    logger.info("SALDO CUENTA %s: %s", format_pic(ws_account_id, 8, 0), format_pic(ws_balance, 9, 2, signed=True))
    # TODO(legacy2modern): COBOL-FILE-IO (linea 32) CLOSE CLIENTES


def error_exit():
    global ws_status
    logger.info("SALDO NEGATIVO EN CUENTA %s", format_pic(ws_account_id, 8, 0))
    ws_status = "99"
    sys.exit(0)


def main():
    main_logic()


class SqlResult:
    def __init__(self, code, state, row=None):
        self.code = code
        self.state = state
        self.row = row


def sql_query(sql, params):
    try:
        cursor = db.cursor()
        try:
            cursor.execute(sql, params)
            rows = cursor.fetchmany(2)
        finally:
            cursor.close()
    except Exception as error:
        return sql_failure(error)
    if not rows:
        return SqlResult(100, "02000")
    if len(rows) > 1:
        return SqlResult(-811, "21000")
    return SqlResult(0, "00000", rows[0])


def sql_update(sql, params):
    try:
        cursor = db.cursor()
        try:
            cursor.execute(sql, params)
            count = cursor.rowcount
        finally:
            cursor.close()
    except Exception as error:
        return sql_failure(error)
    if count == 0:
        return SqlResult(100, "02000")
    return SqlResult(0, "00000")


def sql_commit():
    try:
        db.commit()
    except Exception as error:
        return sql_failure(error)
    return SqlResult(0, "00000")


def sql_rollback():
    try:
        db.rollback()
    except Exception as error:
        return sql_failure(error)
    return SqlResult(0, "00000")


def sql_failure(error):
    logger.error("Error SQL: %s", error)
    return SqlResult(-1, getattr(error, "sqlstate", None) or "HY000")


def sql_decimal(value, scale):
    unit = Decimal(1).scaleb(-scale)
    if value is None:
        return Decimal(0).quantize(unit)
    return Decimal(str(value).strip()).quantize(unit, rounding=ROUND_DOWN)


def sql_int(value):
    if value is None:
        return 0
    return int(Decimal(str(value).strip()))


def sql_text(value, width):
    text = "" if value is None else str(value)
    return text.ljust(width)[:width] if width else text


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
