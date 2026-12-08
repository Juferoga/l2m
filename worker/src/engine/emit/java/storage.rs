pub(super) const STORAGE: &str = r#"private static byte[] _cobolMemory(String... parts) {
    return java.util.HexFormat.of().parseHex(String.join("", parts));
}

private static byte[] _cobolBytes(String text) {
    var bytes = new java.io.ByteArrayOutputStream();
    text.codePoints().forEach(code -> {
        if (code >= 0xE080 && code <= 0xE0FF) {
            bytes.write(code - 0xE000);
        } else {
            bytes.writeBytes(Character.toString(code).getBytes(java.nio.charset.StandardCharsets.UTF_8));
        }
    });
    return bytes.toByteArray();
}

private static String _cobolText(byte[] data) {
    var text = new StringBuilder(data.length);
    for (byte raw : data) {
        int value = Byte.toUnsignedInt(raw);
        text.append((char) (value < 128 ? value : 0xE000 + value));
    }
    return text.toString();
}

private static void _cobolWriteText(byte[] data, int offset, int width, String text) {
    byte[] bytes = _cobolBytes(text);
    int size = Math.min(width, bytes.length);
    System.arraycopy(bytes, 0, data, offset, size);
    java.util.Arrays.fill(data, offset + size, offset + width, (byte) ' ');
}

private record _CobolDigits(byte[] data, boolean negative) {}

private static _CobolDigits _cobolDisplayDigits(byte[] data, String mode) {
    boolean leading = mode.startsWith("leading");
    int at = leading ? 0 : data.length - 1;
    if (mode.endsWith("separate")) {
        byte[] digits = java.util.Arrays.copyOfRange(data, leading ? 1 : 0, leading ? data.length : at);
        return new _CobolDigits(digits, data[at] == '-');
    }
    if (mode.endsWith("overpunch") && data[at] >= 'p' && data[at] <= 'y') {
        byte[] digits = data.clone();
        digits[at] -= 64;
        return new _CobolDigits(digits, true);
    }
    return new _CobolDigits(data, false);
}

private static java.math.BigInteger _cobolNumber(byte[] data, String mode, boolean signed) {
    if (mode.equals("binary")) {
        return signed ? new java.math.BigInteger(data) : new java.math.BigInteger(1, data);
    }
    if (mode.equals("packed")) {
        var value = java.math.BigInteger.ZERO;
        var ten = java.math.BigInteger.TEN;
        for (int at = 0; at < data.length; at++) {
            value = value.multiply(ten).add(java.math.BigInteger.valueOf((data[at] & 255) >> 4));
            if (at + 1 < data.length) {
                value = value.multiply(ten).add(java.math.BigInteger.valueOf(data[at] & 15));
            }
        }
        return signed && (data[data.length - 1] & 15) == 13 ? value.negate() : value;
    }
    var digits = _cobolDisplayDigits(data, mode);
    long value = 0;
    for (byte digit : digits.data()) {
        value = value * 10 + (digit & 15);
    }
    return java.math.BigInteger.valueOf(digits.negative() ? -value : value);
}

private static String _cobolPadDigits(String value, int width) {
    return "0".repeat(Math.max(0, width - value.length())) + value;
}

private static void _cobolWriteNumber(byte[] data, int offset, int width, String mode, int digits,
                                      boolean signed, java.math.BigInteger value) {
    var magnitude = value.abs().mod(java.math.BigInteger.TEN.pow(digits));
    boolean negative = signed && value.signum() < 0 && magnitude.signum() != 0;
    if (mode.equals("binary")) {
        long raw = (negative ? magnitude.negate() : magnitude).longValue();
        for (int at = offset + width - 1; at >= offset; at--) {
            data[at] = (byte) raw;
            raw >>= 8;
        }
        return;
    }
    if (mode.equals("packed")) {
        String sign = negative ? "d" : signed ? "c" : "f";
        byte[] raw = _cobolMemory(_cobolPadDigits(magnitude.toString(), width * 2 - 1) + sign);
        System.arraycopy(raw, 0, data, offset, width);
        return;
    }
    String text = _cobolPadDigits(magnitude.toString(), digits);
    boolean leading = mode.startsWith("leading");
    if (mode.endsWith("separate")) {
        String sign = negative ? "-" : "+";
        text = leading ? sign + text : text + sign;
    }
    byte[] raw = text.getBytes(java.nio.charset.StandardCharsets.US_ASCII);
    if (mode.endsWith("overpunch") && negative) {
        raw[leading ? 0 : raw.length - 1] += 64;
    }
    System.arraycopy(raw, 0, data, offset, width);
}

private static String _cobolDisplay(byte[] data, String mode, int digits, int scale, boolean signed) {
    String text;
    boolean negative;
    if (mode.equals("binary") || mode.equals("packed")) {
        var value = _cobolNumber(data, mode, signed);
        negative = value.signum() < 0 || (mode.equals("packed") && signed && (data[data.length - 1] & 15) == 13);
        text = _cobolPadDigits(value.abs().mod(java.math.BigInteger.TEN.pow(digits)).toString(), digits);
    } else {
        var raw = _cobolDisplayDigits(data, mode);
        text = _cobolText(raw.data());
        negative = raw.negative();
    }
    if (scale != 0) {
        int point = text.length() - scale;
        text = text.substring(0, point) + "." + text.substring(point);
    }
    return (signed ? negative ? "-" : "+" : "") + text;
}

private static boolean _cobolNumeric(byte[] data, String mode, int digits, boolean signed) {
    if (mode.equals("binary")) {
        return true;
    }
    if (mode.equals("packed")) {
        int sign = data[data.length - 1] & 15;
        if (signed ? sign != 12 && sign != 13 : sign != 15) {
            return false;
        }
        int padding = data.length * 2 - 1 - digits;
        for (int at = 0; at < data.length * 2 - 1; at++) {
            int digit = (data[at / 2] >> (at % 2 == 0 ? 4 : 0)) & 15;
            if (at < padding ? digit != 0 : digit >= 10) {
                return false;
            }
        }
        return true;
    }
    if (mode.endsWith("separate")) {
        byte sign = data[mode.startsWith("leading") ? 0 : data.length - 1];
        if (sign != '+' && sign != '-') {
            return false;
        }
    }
    for (byte digit : _cobolDisplayDigits(data, mode).data()) {
        if (digit < '0' || digit > '9') {
            return false;
        }
    }
    return true;
}

private static void _cobolPrint(String text) {
    System.out.writeBytes(_cobolBytes(text + "\n"));
}"#;
