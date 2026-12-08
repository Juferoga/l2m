private static String _rtlInsert(String piece, String text, int at) {
    int cut = Math.min(Math.max(at, 1), text.length() + 1) - 1;
    return text.substring(0, cut) + piece + text.substring(cut);
}