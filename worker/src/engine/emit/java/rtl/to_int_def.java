private static int _rtlStrToIntDef(String text, int fallback) {
    try {
        return Integer.parseInt(text.stripLeading());
    } catch (NumberFormatException error) {
        return fallback;
    }
}