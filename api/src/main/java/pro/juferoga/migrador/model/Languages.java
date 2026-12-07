package pro.juferoga.migrador.model;

import java.util.List;

public final class Languages {

    public static final List<String> SOURCES = List.of("cobol", "delphi");
    public static final List<String> TARGETS = List.of("java", "node", "python", "go", "rust");

    private Languages() {
    }

    public static boolean isSource(String value) {
        return value != null && SOURCES.contains(value);
    }

    public static boolean isTarget(String value) {
        return value != null && TARGETS.contains(value);
    }
}
