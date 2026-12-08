pub(super) const STORAGE: &str = r#"def _cobol_bytes(text):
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
    sys.stdout.buffer.flush()"#;
