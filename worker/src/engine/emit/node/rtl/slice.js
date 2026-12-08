function _rtlSlice(text, start, count) {
    const from = Math.max(start, 1) - 1;
    if (count <= 0 || from >= text.length) {
        return "";
    }
    return text.slice(from, Math.min(text.length, from + count));
}