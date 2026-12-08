function _rtlStrToFloatDef(text, fallback) {
    const trimmed = text.trim();
    return /^[+-]?(\d+(\.\d*)?|\.\d+)([eE][+-]?\d+)?$/.test(trimmed) ? Number(trimmed) : fallback;
}