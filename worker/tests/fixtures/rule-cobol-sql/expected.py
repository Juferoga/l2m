import logging
from decimal import ROUND_DOWN, Decimal

logger = logging.getLogger(__name__)

ws_id = 1001
ws_nombre = "                    "
ws_saldo = Decimal(0)
sqlcode = 0

db = None


def use_db(connection):
    global db
    db = connection


def main():
    global ws_nombre, ws_saldo, sqlcode
    sql_result = sql_query("SELECT NOMBRE, SALDO FROM CLIENTES WHERE ID = ?", [ws_id])
    sqlcode = sql_result.code
    if sql_result.code == 0:
        ws_nombre = sql_text(sql_result.row[0], 20)
        ws_saldo = sql_decimal(sql_result.row[1], 2)
    if sqlcode == 100:
        logger.info("NO EXISTE")
    else:
        ws_saldo = fit_pic(ws_saldo + 10, 7, signed=True)
        sql_result = sql_update("UPDATE CLIENTES SET SALDO = ? WHERE ID = ?", [ws_saldo, ws_id])
        sqlcode = sql_result.code
        sql_result = sql_commit()
        sqlcode = sql_result.code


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


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
