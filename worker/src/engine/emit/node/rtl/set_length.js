function _rtlSetLength(text, size) {
    if (size <= 0) {
        return "";
    }
    return size <= text.length ? text.slice(0, size) : text + "\0".repeat(size - text.length);
}