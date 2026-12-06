pub(super) const SQL_HELPERS: &str = "class SqlResult:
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
        return SqlResult(100, \"02000\")
    if len(rows) > 1:
        return SqlResult(-811, \"21000\")
    return SqlResult(0, \"00000\", rows[0])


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
        return SqlResult(100, \"02000\")
    return SqlResult(0, \"00000\")


def sql_commit():
    try:
        db.commit()
    except Exception as error:
        return sql_failure(error)
    return SqlResult(0, \"00000\")


def sql_rollback():
    try:
        db.rollback()
    except Exception as error:
        return sql_failure(error)
    return SqlResult(0, \"00000\")


def sql_failure(error):
    logger.error(\"Error SQL: %s\", error)
    return SqlResult(-1, getattr(error, \"sqlstate\", None) or \"HY000\")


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
    text = \"\" if value is None else str(value)
    return text.ljust(width)[:width] if width else text";

pub(super) const SQL_CURSORS: &str = "def sql_open(name, sql, params):
    try:
        cursor = db.cursor()
        cursor.execute(sql, params)
    except Exception as error:
        return sql_failure(error)
    sql_cursors[name] = cursor
    return SqlResult(0, \"00000\")


def sql_fetch(name):
    cursor = sql_cursors.get(name)
    if cursor is None:
        return SqlResult(-501, \"24501\")
    try:
        row = cursor.fetchone()
    except Exception as error:
        return sql_failure(error)
    if row is None:
        return SqlResult(100, \"02000\")
    return SqlResult(0, \"00000\", row)


def sql_close(name):
    cursor = sql_cursors.pop(name, None)
    if cursor is None:
        return SqlResult(-501, \"24501\")
    cursor.close()
    return SqlResult(0, \"00000\")";
