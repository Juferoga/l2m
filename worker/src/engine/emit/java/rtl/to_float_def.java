private static double _rtlStrToFloatDef(String text, double fallback) {
    String trimmed = text.strip();
    if (!trimmed.matches("[+-]?(\\d+(\\.\\d*)?|\\.\\d+)([eE][+-]?\\d+)?")) {
        return fallback;
    }
    return Double.parseDouble(trimmed);
}