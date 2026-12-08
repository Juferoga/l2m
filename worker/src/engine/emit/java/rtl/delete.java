private static String _rtlDelete(String text, int from, int count) {
    if (from < 1 || from > text.length() || count <= 0) {
        return text;
    }
    int end = (int) Math.min((long) text.length(), (long) from - 1 + count);
    return text.substring(0, from - 1) + text.substring(end);
}