package pro.juferoga.migrador.service;

public final class SourceText {

    public enum Problem {
        CONTROL,
        BIDI
    }

    private SourceText() {
    }

    public static Problem problem(String text) {
        if (text == null) {
            return null;
        }
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (c < 0x20 && c != '\t' && c != '\n' && c != '\r' && c != '\f') {
                return Problem.CONTROL;
            }
            if ((c >= '\u202A' && c <= '\u202E') || (c >= '\u2066' && c <= '\u2069')) {
                return Problem.BIDI;
            }
        }
        return null;
    }

    public static String stripTrailingEof(String text) {
        int end = text.length();
        while (end > 0 && text.charAt(end - 1) == '\u001A') {
            end--;
        }
        return end == text.length() ? text : text.substring(0, end);
    }
}
