private static String _rtlSetLength(String text, int size) {
    if (size <= 0) {
        return "";
    }
    return size <= text.length() ? text.substring(0, size) : text + "\0".repeat(size - text.length());
}