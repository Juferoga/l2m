function _rtlPosEx(sub, text, start) {
    if (sub === "" || start < 1 || start > text.length) {
        return 0;
    }
    return text.indexOf(sub, start - 1) + 1;
}