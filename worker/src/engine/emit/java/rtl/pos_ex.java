private static int _rtlPosEx(String sub, String text, int start) {
    if (sub.isEmpty() || start < 1 || start > text.length()) {
        return 0;
    }
    return text.indexOf(sub, start - 1) + 1;
}