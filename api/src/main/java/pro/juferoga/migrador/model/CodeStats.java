package pro.juferoga.migrador.model;

import java.nio.charset.StandardCharsets;

public final class CodeStats {

    private CodeStats() {
    }

    public static int lines(String code) {
        if (code == null || code.isEmpty()) {
            return 0;
        }
        int count = 1;
        for (int i = 0; i < code.length(); i++) {
            if (code.charAt(i) == '\n') {
                count++;
            }
        }
        return code.charAt(code.length() - 1) == '\n' ? count - 1 : count;
    }

    public static int utf8Bytes(String code) {
        return code == null ? 0 : code.getBytes(StandardCharsets.UTF_8).length;
    }
}
