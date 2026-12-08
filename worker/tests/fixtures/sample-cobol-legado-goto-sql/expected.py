import logging
import os
import sys
from decimal import ROUND_DOWN, Decimal

logger = logging.getLogger(__name__)

# TODO(legacy2modern): COBOL-COPY (linea 12) COPY PARAMETROS.

reg_cliente = "                                                                                "
ws_account_id = 12345678
ws_month_total = [Decimal(0)] * 12
ws_index = 1
ws_status = "00"
sqlcode = 0
clientes_estado = "00"
_cobol_area_0 = bytearray.fromhex("3030303030303030303030")

db = None


def use_db(connection):
    global db
    db = connection


def main_logic() -> int:
    global ws_month_total, sqlcode, clientes_estado
    clientes_estado = file_open("CLIENTES", "CLIENTES.DAT", "I", False, True, 80)
    sql_result = sql_query("SELECT SALDO FROM CUENTAS WHERE ID = ?", [ws_account_id])
    sqlcode = sql_result.code
    if sql_result.code == 0:
        _cobol_write_number(_cobol_area_0, 0, 11, "trailing-overpunch", 11, True, int(sql_decimal(sql_result.row[0], 2).scaleb(2)))
    if Decimal(_cobol_number(_cobol_area_0[0:11], "trailing-overpunch", True)).scaleb(-2) < 0:
        return 1
    ws_month_total[ws_index - 1] = fit_pic(Decimal(_cobol_number(_cobol_area_0[0:11], "trailing-overpunch", True)).scaleb(-2), 7)
    _cobol_print("SALDO CUENTA " + format_pic(ws_account_id, 8, 0) + ": " + _cobol_display(_cobol_area_0[0:11], "trailing-overpunch", 11, 2, True))
    clientes_estado = file_close("CLIENTES", True)
    return -2


def error_exit() -> int:
    global ws_status
    _cobol_print(f"SALDO NEGATIVO EN CUENTA {format_pic(ws_account_id, 8, 0)}")
    ws_status = "99"
    return -2


def flujo():
    actual = 0
    siguiente = 0
    while actual >= 0:
        siguiente = -1
        match actual:
            case 0:
                siguiente = main_logic()
            case 1:
                siguiente = error_exit()
        if siguiente == -2:
            return
        elif siguiente >= 0:
            actual = siguiente
        elif actual >= 1:
            return
        else:
            actual += 1


def main():
    flujo()


def _cobol_bytes(text):
    return b"".join(bytes((ord(ch) - 0xE000,)) if 0xE080 <= ord(ch) <= 0xE0FF
                    else ch.encode("utf-8") for ch in text)


def _cobol_text(data):
    return "".join(chr(byte if byte < 128 else 0xE000 + byte) for byte in data)


def _cobol_write_text(data, offset, width, text):
    data[offset:offset + width] = _cobol_bytes(text)[:width].ljust(width, b" ")


def _cobol_display_digits(data, mode):
    at = 0 if mode.startswith("leading") else -1
    if mode.endswith("separate"):
        return data[1:] if at == 0 else data[:-1], data[at] == ord("-")
    if mode.endswith("overpunch") and ord("p") <= data[at] <= ord("y"):
        data = bytearray(data)
        data[at] -= 64
        return data, True
    return data, False


def _cobol_number(data, mode, signed):
    if mode == "binary":
        return int.from_bytes(data, "big", signed=signed)
    if mode == "packed":
        digits = [digit for byte in data for digit in (byte >> 4, byte & 15)]
        sign = digits.pop()
        negative = signed and sign == 13
    else:
        text, negative = _cobol_display_digits(data, mode)
        digits = [byte & 15 for byte in text]
    value = 0
    for digit in digits:
        value = value * 10 + digit
    return -value if negative else value


def _cobol_write_number(data, offset, width, mode, digits, signed, value):
    magnitude = abs(value) % 10 ** digits
    negative = signed and value < 0 and magnitude != 0
    if mode == "binary":
        mask = (1 << (width * 8)) - 1
        raw = ((-magnitude if negative else magnitude) & mask).to_bytes(width, "big")
    elif mode == "packed":
        sign = "d" if negative else "c" if signed else "f"
        raw = bytes.fromhex(str(magnitude).zfill(width * 2 - 1) + sign)
    else:
        raw = bytearray(str(magnitude).zfill(digits), "ascii")
        leading = mode.startswith("leading")
        if mode.endswith("separate"):
            sign = b"-" if negative else b"+"
            raw = sign + raw if leading else raw + sign
        elif mode.endswith("overpunch") and negative:
            raw[0 if leading else -1] += 64
    data[offset:offset + width] = raw


def _cobol_display(data, mode, digits, scale, signed):
    if mode in ("binary", "packed"):
        value = _cobol_number(data, mode, signed)
        negative = value < 0 or (mode == "packed" and signed and data[-1] & 15 == 13)
        text = str(abs(value) % 10 ** digits).zfill(digits)
    else:
        raw, negative = _cobol_display_digits(data, mode)
        text = _cobol_text(raw)
    if scale:
        text = text[:-scale] + "." + text[-scale:]
    return (("-" if negative else "+") if signed else "") + text


def _cobol_numeric(data, mode, digits, signed):
    if mode == "binary":
        return True
    if mode == "packed":
        nibbles = [digit for byte in data for digit in (byte >> 4, byte & 15)]
        sign = nibbles.pop()
        return ((sign in (12, 13) if signed else sign == 15)
                and all(digit < 10 for digit in nibbles[-digits:])
                and all(digit == 0 for digit in nibbles[:-digits]))
    if mode.endswith("separate") and data[0 if mode.startswith("leading") else -1] not in b"+-":
        return False
    text, _ = _cobol_display_digits(data, mode)
    return all(48 <= byte <= 57 for byte in text)


def _cobol_print(text):
    sys.stdout.buffer.write(_cobol_bytes(text) + b"\n")
    sys.stdout.buffer.flush()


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
