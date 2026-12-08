pub(super) const STORAGE: &str = r#"func _cobolMemory(text string) []byte {
    data, err := hex.DecodeString(text)
    if err != nil {
        panic(err)
    }
    return data
}

func _cobolBytes(text string) []byte {
    bytes := make([]byte, 0, len(text))
    for _, ch := range text {
        if ch >= 0xe080 && ch <= 0xe0ff {
            bytes = append(bytes, byte(ch-0xe000))
        } else {
            bytes = append(bytes, string(ch)...)
        }
    }
    return bytes
}

func _cobolText(data []byte) string {
    text := make([]rune, len(data))
    for at, byte := range data {
        text[at] = rune(byte)
        if byte >= 128 {
            text[at] += 0xe000
        }
    }
    return string(text)
}

func _cobolWriteText(data []byte, text string) {
    size := copy(data, _cobolBytes(text))
    for at := size; at < len(data); at++ {
        data[at] = ' '
    }
}

func _cobolDisplayDigits(data []byte, mode string) ([]byte, bool) {
    leading := strings.HasPrefix(mode, "leading")
    at := len(data) - 1
    if leading {
        at = 0
    }
    if strings.HasSuffix(mode, "separate") {
        if leading {
            return data[1:], data[at] == '-'
        }
        return data[:at], data[at] == '-'
    }
    if strings.HasSuffix(mode, "overpunch") && data[at] >= 'p' && data[at] <= 'y' {
        digits := append([]byte(nil), data...)
        digits[at] -= 64
        return digits, true
    }
    return data, false
}

func _cobolNumber(data []byte, mode string, signed bool) *big.Int {
    if mode == "binary" {
        value := new(big.Int).SetBytes(data)
        if signed && data[0] >= 128 {
            value.Sub(value, new(big.Int).Lsh(big.NewInt(1), uint(len(data)*8)))
        }
        return value
    }
    if mode == "packed" {
        value := big.NewInt(0)
        ten := big.NewInt(10)
        for at, byte := range data {
            value.Mul(value, ten).Add(value, big.NewInt(int64(byte>>4)))
            if at+1 < len(data) {
                value.Mul(value, ten).Add(value, big.NewInt(int64(byte&15)))
            }
        }
        if signed && (data[len(data)-1]&15) == 13 {
            value.Neg(value)
        }
        return value
    }
    text, negative := _cobolDisplayDigits(data, mode)
    value := int64(0)
    for _, digit := range text {
        value = value*10 + int64(digit&15)
    }
    if negative {
        value = -value
    }
    return big.NewInt(value)
}

func _cobolMagnitude(value *big.Int, digits int) *big.Int {
    modulus := new(big.Int).Exp(big.NewInt(10), big.NewInt(int64(digits)), nil)
    return new(big.Int).Mod(new(big.Int).Abs(value), modulus)
}

func _cobolWriteNumber(data []byte, mode string, digits int, signed bool, value *big.Int) {
    magnitude := _cobolMagnitude(value, digits)
    negative := signed && value.Sign() < 0 && magnitude.Sign() != 0
    if mode == "binary" {
        raw := magnitude.Int64()
        if negative {
            raw = -raw
        }
        for at := len(data) - 1; at >= 0; at-- {
            data[at] = byte(raw)
            raw >>= 8
        }
        return
    }
    if mode == "packed" {
        sign := "f"
        if negative {
            sign = "d"
        } else if signed {
            sign = "c"
        }
        copy(data, _cobolMemory(fmt.Sprintf("%0*d", len(data)*2-1, magnitude)+sign))
        return
    }
    text := fmt.Sprintf("%0*d", digits, magnitude)
    leading := strings.HasPrefix(mode, "leading")
    at := len(data) - 1
    if leading {
        at = 0
    }
    if strings.HasSuffix(mode, "separate") {
        if leading {
            copy(data[1:], text)
        } else {
            copy(data[:at], text)
        }
        data[at] = '+'
        if negative {
            data[at] = '-'
        }
    } else {
        copy(data, text)
        if strings.HasSuffix(mode, "overpunch") && negative {
            data[at] += 64
        }
    }
}

func _cobolDisplay(data []byte, mode string, digits int, scale int, signed bool) string {
    var text string
    var negative bool
    if mode == "binary" || mode == "packed" {
        value := _cobolNumber(data, mode, signed)
        negative = value.Sign() < 0 || (mode == "packed" && signed && (data[len(data)-1]&15) == 13)
        text = fmt.Sprintf("%0*d", digits, _cobolMagnitude(value, digits))
    } else {
        raw, sign := _cobolDisplayDigits(data, mode)
        text, negative = _cobolText(raw), sign
    }
    if scale != 0 {
        chars := []rune(text)
        point := len(chars) - scale
        text = string(chars[:point]) + "." + string(chars[point:])
    }
    if signed {
        if negative {
            return "-" + text
        }
        return "+" + text
    }
    return text
}

func _cobolNumeric(data []byte, mode string, digits int, signed bool) bool {
    if mode == "binary" {
        return true
    }
    if mode == "packed" {
        sign := data[len(data)-1] & 15
        if (signed && sign != 12 && sign != 13) || (!signed && sign != 15) {
            return false
        }
        padding := len(data)*2 - 1 - digits
        for at := 0; at < len(data)*2-1; at++ {
            digit := (data[at/2] >> (4 - 4*(at%2))) & 15
            if (at < padding && digit != 0) || (at >= padding && digit >= 10) {
                return false
            }
        }
        return true
    }
    if strings.HasSuffix(mode, "separate") {
        at := len(data) - 1
        if strings.HasPrefix(mode, "leading") {
            at = 0
        }
        if data[at] != '+' && data[at] != '-' {
            return false
        }
    }
    text, _ := _cobolDisplayDigits(data, mode)
    for _, digit := range text {
        if digit < '0' || digit > '9' {
            return false
        }
    }
    return true
}"#;
