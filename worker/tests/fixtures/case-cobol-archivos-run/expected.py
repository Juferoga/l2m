import logging
import os
import sys
from decimal import Decimal, localcontext

logger = logging.getLogger(__name__)

reg_ent = "          "
s_nom = "      "
s_num = Decimal(0)
reg_falta = "     "
ws_ruta = "salida.txt          "
ws_fs = "  "
ws_n = 0
salida_estado = "00"
falta_estado = "00"
registro_leido = ""


def main():
    global reg_ent, s_nom, s_num, ws_fs, ws_n, salida_estado, falta_estado, registro_leido
    with localcontext(prec=41):
        ws_fs = file_open("ENTRADA", "entrada", "I", False, False, 0)
        salida_estado = file_open("SALIDA", ws_ruta, "O", False, True, 0)
        logger.info("ESTADO %s", ws_fs)
        while ws_fs != "10":
            ws_fs = file_read("ENTRADA", 10, False, False)
            if ws_fs < "10":
                registro_leido = file_record("ENTRADA")
                reg_ent = registro_leido[:10].ljust(10)
                ws_n = fit_pic(ws_n + 1, 2)
                s_nom = reg_ent[:6].ljust(6)
                s_num = ws_n * Decimal("-1.5")
                salida_estado = file_write("SALIDA", s_nom + rec_digits(s_num, 1, 4, True), 0, 0, True)
                logger.info("LEIDO [%s] %s", reg_ent, ws_fs)
        logger.info("FIN %s %s", ws_fs, format_pic(ws_n, 2, 0))
        ws_fs = file_close("ENTRADA", False)
        salida_estado = file_close("SALIDA", True)
        falta_estado = file_open("FALTA", "falta.txt", "I", False, True, 0)
        logger.info("NO LLEGA")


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


def rec_num(text, scale):
    digits = "0"
    negative = False
    for at, ch in enumerate(text):
        last = at == len(text) - 1
        if "0" <= ch <= "9":
            digits += ch
        elif last and "p" <= ch <= "y":
            digits += chr(ord(ch) - 64)
            negative = True
        elif last and "J" <= ch <= "R":
            digits += chr(ord(ch) - 25)
            negative = True
        elif last and "A" <= ch <= "I":
            digits += chr(ord(ch) - 16)
        else:
            digits += "0"
            negative = negative or (last and ch == "}")
    value = Decimal(int(digits)).scaleb(-scale)
    return -value if negative else value


def rec_digits(value, scale, width, signed):
    scaled = int(Decimal(value).scaleb(scale))
    text = str(abs(scaled)).zfill(width)[-width:]
    if signed and scaled < 0:
        text = text[:-1] + chr(ord(text[-1]) + 64)
    return text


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
