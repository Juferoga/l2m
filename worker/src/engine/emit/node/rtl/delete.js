function _rtlDelete(text, from, count) {
    if (from < 1 || from > text.length || count <= 0) {
        return text;
    }
    return text.slice(0, from - 1) + text.slice(Math.min(text.length, from - 1 + count));
}