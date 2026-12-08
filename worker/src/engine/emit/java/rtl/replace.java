private static String _rtlReplace(String text, String from, String to, boolean all) {
    if (from.isEmpty()) {
        return text;
    }
    if (all) {
        return text.replace(from, to);
    }
    return text.replaceFirst(java.util.regex.Pattern.quote(from), java.util.regex.Matcher.quoteReplacement(to));
}