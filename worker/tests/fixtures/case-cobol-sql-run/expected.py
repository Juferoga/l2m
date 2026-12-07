import logging
from decimal import ROUND_DOWN, Decimal

logger = logging.getLogger(__name__)

ws_id = 1001
ws_nombre = "            "
ws_saldo = Decimal(0)
ws_nota = "it's */ ${x} \\u000a \"q\" "
ws_ind = 0
ws_filas = 0
sqlcode = 0

db = None
sql_cursors = {}


def use_db(connection):
    global db
    db = connection


def main():
    global ws_id, ws_nombre, ws_saldo, ws_nota, ws_ind, ws_filas, sqlcode
    sql_result = sql_query("SELECT NOMBRE, SALDO FROM CUENTAS WHERE ID = ?", [ws_id])
    sqlcode = sql_result.code
    if sql_result.code == 0:
        ws_nombre = sql_text(sql_result.row[0], 12)
        if sql_result.row[1] is None:
            ws_ind = -1
        else:
            ws_ind = 0
            ws_saldo = sql_decimal(sql_result.row[1], 2)
    logger.info("SELECT %s %s|%s %s", format_pic(sqlcode, 9, 0, signed=True), ws_nombre, format_pic(ws_saldo, 7, 2, signed=True), format_pic(ws_ind, 4, 0, signed=True))
    sql_result = sql_query("SELECT NOTA FROM CUENTAS WHERE ID = ?", [ws_id])
    sqlcode = sql_result.code
    if sql_result.code == 0:
        if sql_result.row[0] is None:
            ws_ind = -1
        else:
            ws_ind = 0
            ws_nota = sql_text(sql_result.row[0], 24)
    logger.info("NOTA %s %s %s", format_pic(sqlcode, 9, 0, signed=True), format_pic(ws_ind, 4, 0, signed=True), ws_nota)
    ws_saldo = fit_pic(ws_saldo + Decimal("100.25"), 7, signed=True)
    sql_result = sql_update("UPDATE CUENTAS SET SALDO = ?, NOTA = ? WHERE ID = ? AND NOMBRE <> 'O''Brien */ ${y} \\u000a \"z\"'", [ws_saldo, ws_nota, ws_id])
    sqlcode = sql_result.code
    logger.info("UPDATE %s", format_pic(sqlcode, 9, 0, signed=True))
    sql_result = sql_update("INSERT INTO MOVIMIENTOS (CUENTA, MONTO, NOTA) VALUES (?, ?, 'abono')", [ws_id, ws_saldo])
    sqlcode = sql_result.code
    logger.info("INSERT %s", format_pic(sqlcode, 9, 0, signed=True))
    sql_result = sql_update("DELETE FROM PENDIENTES WHERE CUENTA = ?", [ws_id])
    sqlcode = sql_result.code
    logger.info("DELETE %s", format_pic(sqlcode, 9, 0, signed=True))
    ws_id = 9999
    sql_result = sql_query("SELECT NOMBRE FROM CUENTAS WHERE ID = ?", [ws_id])
    sqlcode = sql_result.code
    if sql_result.code == 0:
        ws_nombre = sql_text(sql_result.row[0], 12)
    if sqlcode == 100:
        logger.info("NO ENCONTRADO %s %s", format_pic(ws_id, 6, 0), ws_nombre)
    sql_result = sql_open("C1", "SELECT ID, SALDO FROM CUENTAS WHERE SALDO > ? ORDER BY ID", [ws_saldo])
    sqlcode = sql_result.code
    while sqlcode == 0:
        sql_result = sql_fetch("C1")
        sqlcode = sql_result.code
        if sql_result.code == 0:
            ws_id = sql_int(sql_result.row[0])
            ws_saldo = sql_decimal(sql_result.row[1], 2)
        if sqlcode == 0:
            ws_filas = fit_pic(ws_filas + 1, 3)
            logger.info("FILA %s %s", format_pic(ws_id, 6, 0), format_pic(ws_saldo, 7, 2, signed=True))
    logger.info("FIN CURSOR %s", format_pic(sqlcode, 9, 0, signed=True))
    sql_result = sql_close("C1")
    sqlcode = sql_result.code
    sql_result = sql_commit()
    sqlcode = sql_result.code
    logger.info("FILAS %s %s", format_pic(ws_filas, 3, 0), format_pic(sqlcode, 9, 0, signed=True))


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


def sql_open(name, sql, params):
    try:
        cursor = db.cursor()
        cursor.execute(sql, params)
    except Exception as error:
        return sql_failure(error)
    sql_cursors[name] = cursor
    return SqlResult(0, "00000")


def sql_fetch(name):
    cursor = sql_cursors.get(name)
    if cursor is None:
        return SqlResult(-501, "24501")
    try:
        row = cursor.fetchone()
    except Exception as error:
        return sql_failure(error)
    if row is None:
        return SqlResult(100, "02000")
    return SqlResult(0, "00000", row)


def sql_close(name):
    cursor = sql_cursors.pop(name, None)
    if cursor is None:
        return SqlResult(-501, "24501")
    cursor.close()
    return SqlResult(0, "00000")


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
