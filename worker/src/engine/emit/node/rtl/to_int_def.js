function _rtlStrToIntDef(text, fallback) {
    if (!/^\s*[+-]?\d+$/.test(text)) {
        return fallback;
    }
    const value = Number.parseInt(text, 10);
    return value >= -2147483648 && value <= 2147483647 ? value : fallback;
}