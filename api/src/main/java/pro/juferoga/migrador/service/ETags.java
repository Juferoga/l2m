package pro.juferoga.migrador.service;

import java.util.HexFormat;

public final class ETags {

    private ETags() {
    }

    public static String of(String body) {
        return "\"" + HexFormat.of().formatHex(Hashing.sha256(body), 0, 16) + "\"";
    }

    public static boolean matches(String ifNoneMatch, String etag) {
        if (ifNoneMatch == null || etag == null) {
            return false;
        }
        for (String candidate : ifNoneMatch.split(",")) {
            String value = candidate.trim();
            if (value.startsWith("W/")) {
                value = value.substring(2);
            }
            if (value.equals(etag) || value.equals("*")) {
                return true;
            }
        }
        return false;
    }
}
