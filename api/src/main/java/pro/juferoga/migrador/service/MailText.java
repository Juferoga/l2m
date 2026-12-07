package pro.juferoga.migrador.service;

import java.util.Locale;
import java.util.regex.Pattern;

public final class MailText {

    public static final int MAX_SUBJECT = 150;

    private static final Pattern UNSAFE = Pattern.compile("[\\p{Cntrl}\\p{Zl}\\p{Zp}\\u200B-\\u200F\\u202A-\\u202E\\u2060-\\u2069\\uFEFF]");
    private static final Pattern SPACES = Pattern.compile("\\s+");
    private static final Pattern EMAIL = Pattern.compile("^[A-Za-z0-9._%+-]{1,64}@[A-Za-z0-9-]++(?:\\.[A-Za-z0-9-]++)++$");
    private static final Pattern ID = Pattern.compile("^[A-Za-z0-9-]{1,40}$");
    private static final Pattern SAFE_URL = Pattern.compile("^https://[A-Za-z0-9.-]+(:[0-9]{1,5})?(/[A-Za-z0-9._~/?=%@-]*)?$");
    private static final Pattern DOMAIN = Pattern.compile("^[A-Za-z0-9]([A-Za-z0-9.-]{0,251}[A-Za-z0-9])?(:[0-9]{1,5})?$");

    private MailText() {
    }

    public static String singleLine(String value, int max) {
        if (value == null) {
            return "";
        }
        String clean = SPACES.matcher(UNSAFE.matcher(value).replaceAll(" ")).replaceAll(" ").strip();
        if (clean.codePointCount(0, clean.length()) <= max) {
            return clean;
        }
        int end = clean.offsetByCodePoints(0, Math.max(1, max - 1));
        return clean.substring(0, end).strip() + "…";
    }

    public static String subject(String value) {
        return singleLine(value, MAX_SUBJECT);
    }

    public static boolean email(String value) {
        return value != null && value.length() <= Owners.MAX_LENGTH && EMAIL.matcher(value).matches()
                && !Owners.ANONYMOUS.equals(value);
    }

    public static boolean id(String value) {
        return value != null && ID.matcher(value).matches();
    }

    public static boolean safeUrl(String value) {
        return value != null && SAFE_URL.matcher(value).matches();
    }

    public static boolean domain(String value) {
        return value != null && DOMAIN.matcher(value).matches() && !value.contains("..");
    }

    public static String mask(String email) {
        if (email == null || email.indexOf('@') < 1) {
            return "***";
        }
        int at = email.indexOf('@');
        return email.substring(0, 1) + "***" + email.substring(at).toLowerCase(Locale.ROOT);
    }
}
