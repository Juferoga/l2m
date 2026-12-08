import logging
import os
import sys
from decimal import ROUND_DOWN, Decimal

logger = logging.getLogger(__name__)

# TODO(legacy2modern): COBOL-REDEFINES (linea 15) 01 WS-BALANCE-TEXT REDEFINES WS-BALANCE PIC X(11).
# TODO(legacy2modern): COBOL-COPY (linea 12) COPY PARAMETROS.

reg_cliente = "                                                                                "
ws_account_id = 12345678
ws_balance = Decimal(0)
ws_month_total = [Decimal(0)] * 12
ws_index = 1
ws_status = "00"
sqlcode = 0
clientes_estado = "00"

db = None


def use_db(connection):
    global db
    db = connection


def main_logic():
    global ws_balance, ws_month_total, sqlcode, clientes_estado
    clientes_estado = file_open("CLIENTES", "CLIENTES.DAT", "I", False, True, 80)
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
    clientes_estado = file_close("CLIENTES", True)


def error_exit():
    global ws_status
    logger.info("SALDO NEGATIVO EN CUENTA %s", format_pic(ws_account_id, 8, 0))
    ws_status = "99"
    sys.exit(0)


def main():
    main_logic()


cob_files = {}


def file_path(assigned):
    path = str(assigned).strip()
    if "/" not in path and "\\" not in path:
        key = "".join(ch if ch.isascii() and (ch.isalnum() or ch == "_") else "_" for ch in path)
        for variable in (f"DD_{key}", f"dd_{key}"):
            value = os.environ.get(variable)
            if value:
                return value
    return path


def file_status(name, status, strict):
    if strict and status[0] >= "1":
        reasons = {
            "10": "end of file",
            "35": "file does not exist",
            "37": "permission denied",
            "41": "file already open",
            "42": "file not open",
            "46": "read after end of file",
            "47": "input denied",
            "48": "output denied",
        }
        sys.stdout.flush()
        reason = reasons.get(status, "permanent error")
        print(f"libcob: error: {reason} (status = {status}) for file {name}", file=sys.stderr)
        sys.exit(1)
    return status


def file_open(name, assigned, mode, optional, strict, fixed_width):
    if name in cob_files:
        return file_status(name, "41", strict)
    path = file_path(assigned)
    exists = os.path.exists(path)
    try:
        if mode == "I":
            if not exists:
                if not optional:
                    return file_status(name, "35", strict)
                cob_files[name] = {"mode": mode, "handle": None, "rest": None, "record": "", "ended": False, "width": fixed_width}
                return "05"
            encoding = "latin-1" if fixed_width else "utf-8"
            handle = open(path, "r", encoding=encoding, errors="replace", newline="")
            cob_files[name] = {"mode": mode, "handle": handle, "rest": None, "record": "", "ended": False, "width": fixed_width}
            return "00"
        status = "00"
        if mode == "E" and not exists:
            if not optional:
                return file_status(name, "35", strict)
            status = "05"
        encoding = "latin-1" if fixed_width else "utf-8"
        errors = "replace" if fixed_width else "strict"
        handle = open(path, "a" if mode == "E" else "w", encoding=encoding, errors=errors, newline="")
        cob_files[name] = {"mode": mode, "handle": handle, "pending": False, "width": fixed_width}
        return status
    except (PermissionError, IsADirectoryError):
        return file_status(name, "37", strict)
    except OSError:
        return file_status(name, "30", strict)


def file_close(name, strict):
    file = cob_files.pop(name, None)
    if file is None:
        return file_status(name, "42", strict)
    try:
        if file["handle"] is not None:
            if file.get("pending"):
                file["handle"].write("\n")
            file["handle"].close()
    except OSError:
        return file_status(name, "30", strict)
    return "00"


def file_read(name, width, strict, at_end):
    file = cob_files.get(name)
    if file is None or file["mode"] != "I":
        return file_status(name, "47", strict)
    if file["ended"]:
        return file_status(name, "46", strict)
    if file["width"]:
        try:
            data = file["handle"].read(width) if file["handle"] is not None else ""
        except OSError:
            return file_status(name, "30", strict)
        if not data:
            file["ended"] = True
            return "10" if at_end else file_status(name, "10", strict)
        file["record"] = data + file["record"][len(data):]
        file["record"] = file["record"].ljust(width, "\x00")
        return "00"
    line = file["rest"]
    file["rest"] = None
    if line is None:
        line = file["handle"].readline() if file["handle"] is not None else ""
        if line == "":
            file["ended"] = True
            return "10" if at_end else file_status(name, "10", strict)
        if line.endswith("\n"):
            line = line[:-1]
        if line.endswith("\r"):
            line = line[:-1]
    status = "00"
    if len(line) > width:
        file["rest"] = line[width:]
        line = line[:width]
        status = "06"
    file["record"] = line.ljust(width)
    return status


def file_record(name):
    file = cob_files.get(name)
    return file["record"] if file is not None else ""


def file_write(name, text, when, lines, strict):
    file = cob_files.get(name)
    if file is None or file["mode"] == "I":
        return file_status(name, "48", strict)
    width = file["width"]
    if width:
        data = text[:width].ljust(width)
    else:
        advance = "\f" if lines < 0 else "\r" if lines == 0 else "\n" * lines
        before = advance if when == 1 else ""
        after = advance if when == 2 else "\n" if when == 0 else ""
        file["pending"] = when == 1
        data = before + text.rstrip(" ") + after
    try:
        file["handle"].write(data)
        file["handle"].flush()
    except OSError:
        return file_status(name, "30", strict)
    return "00"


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
