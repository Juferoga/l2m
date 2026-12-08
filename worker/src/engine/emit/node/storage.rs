pub(super) const STORAGE: &str = r#"function _cobolBytes(text) {
    const bytes = [];
    for (const ch of text) {
        const code = ch.codePointAt(0);
        if (code >= 0xE080 && code <= 0xE0FF) {
            bytes.push(code - 0xE000);
        } else {
            bytes.push(...Buffer.from(ch, "utf8"));
        }
    }
    return Buffer.from(bytes);
}

function _cobolText(data) {
    return Array.from(data, byte => String.fromCharCode(byte < 128 ? byte : 0xE000 + byte)).join("");
}

function _cobolWriteText(data, offset, width, text) {
    data.fill(32, offset, offset + width);
    _cobolBytes(text).copy(data, offset, 0, width);
}

function _cobolDisplayDigits(data, mode) {
    const leading = mode.startsWith("leading");
    const at = leading ? 0 : data.length - 1;
    if (mode.endsWith("separate")) {
        return [leading ? data.subarray(1) : data.subarray(0, at), data[at] === 45];
    }
    if (mode.endsWith("overpunch") && data[at] >= 112 && data[at] <= 121) {
        const digits = Buffer.from(data);
        digits[at] -= 64;
        return [digits, true];
    }
    return [data, false];
}

function _cobolNumber(data, mode, signed) {
    let value = 0n;
    if (mode === "binary") {
        for (const byte of data) {
            value = value * 256n + BigInt(byte);
        }
        return signed ? BigInt.asIntN(data.length * 8, value) : value;
    }
    if (mode === "packed") {
        for (let at = 0; at < data.length; at++) {
            value = value * 10n + BigInt(data[at] >> 4);
            if (at + 1 < data.length) {
                value = value * 10n + BigInt(data[at] & 15);
            }
        }
        return signed && (data.at(-1) & 15) === 13 ? -value : value;
    }
    const [text, negative] = _cobolDisplayDigits(data, mode);
    for (const byte of text) {
        value = value * 10n + BigInt(byte & 15);
    }
    return negative ? -value : value;
}

function _cobolWriteNumber(data, offset, width, mode, digits, signed, value) {
    const magnitude = (value < 0n ? -value : value) % 10n ** BigInt(digits);
    const negative = signed && value < 0n && magnitude !== 0n;
    if (mode === "binary") {
        let raw = BigInt.asUintN(width * 8, negative ? -magnitude : magnitude);
        for (let at = offset + width - 1; at >= offset; at--) {
            data[at] = Number(raw & 255n);
            raw >>= 8n;
        }
        return;
    }
    if (mode === "packed") {
        const sign = negative ? "d" : signed ? "c" : "f";
        Buffer.from(magnitude.toString().padStart(width * 2 - 1, "0") + sign, "hex").copy(data, offset);
        return;
    }
    let raw = magnitude.toString().padStart(digits, "0");
    const leading = mode.startsWith("leading");
    if (mode.endsWith("separate")) {
        const sign = negative ? "-" : "+";
        raw = leading ? sign + raw : raw + sign;
    } else if (mode.endsWith("overpunch") && negative) {
        const at = leading ? 0 : raw.length - 1;
        raw = raw.slice(0, at) + String.fromCharCode(raw.charCodeAt(at) + 64) + raw.slice(at + 1);
    }
    data.write(raw, offset, width, "ascii");
}

function _cobolDisplay(data, mode, digits, scale, signed) {
    let text;
    let negative;
    if (mode === "binary" || mode === "packed") {
        const value = _cobolNumber(data, mode, signed);
        negative = value < 0n || (mode === "packed" && signed && (data.at(-1) & 15) === 13);
        text = ((value < 0n ? -value : value) % 10n ** BigInt(digits)).toString().padStart(digits, "0");
    } else {
        const [raw, sign] = _cobolDisplayDigits(data, mode);
        text = _cobolText(raw);
        negative = sign;
    }
    if (scale) {
        text = text.slice(0, -scale) + "." + text.slice(-scale);
    }
    return (signed ? negative ? "-" : "+" : "") + text;
}

function _cobolNumeric(data, mode, digits, signed) {
    if (mode === "binary") {
        return true;
    }
    if (mode === "packed") {
        const nibbles = Array.from(data).flatMap(byte => [byte >> 4, byte & 15]);
        const sign = nibbles.pop();
        return (signed ? sign === 12 || sign === 13 : sign === 15)
            && nibbles.slice(-digits).every(digit => digit < 10)
            && nibbles.slice(0, -digits).every(digit => digit === 0);
    }
    if (mode.endsWith("separate") && ![43, 45].includes(data[mode.startsWith("leading") ? 0 : data.length - 1])) {
        return false;
    }
    const [text] = _cobolDisplayDigits(data, mode);
    return text.every(byte => byte >= 48 && byte <= 57);
}"#;
