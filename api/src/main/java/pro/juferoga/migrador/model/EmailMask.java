package pro.juferoga.migrador.model;

public final class EmailMask {

    public static final String HIDDEN = "•••";

    private EmailMask() {
    }

    public static String mask(String email) {
        if (email == null || email.isEmpty()) {
            return HIDDEN;
        }
        int at = email.lastIndexOf('@');
        if (at < 0) {
            return visible(email) + HIDDEN;
        }
        String domain = email.substring(at + 1);
        int dot = domain.lastIndexOf('.');
        String name = dot < 0 ? domain : domain.substring(0, dot);
        String suffix = dot < 0 ? "" : domain.substring(dot);
        return visible(email.substring(0, at)) + HIDDEN + "@" + visible(name) + HIDDEN + suffix;
    }

    private static String visible(String part) {
        int length = part.codePointCount(0, part.length());
        int keep = Math.max(0, Math.min(2, length - 1));
        return part.substring(0, part.offsetByCodePoints(0, keep));
    }
}
