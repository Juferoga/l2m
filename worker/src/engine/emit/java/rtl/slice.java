private static String _rtlSlice(String text, int start, int count) {
    int from = Math.max(start, 1) - 1;
    if (count <= 0 || from >= text.length()) {
        return "";
    }
    return text.substring(from, (int) Math.min((long) text.length(), (long) from + count));
}