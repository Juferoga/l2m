package pro.juferoga.migrador.model;

import java.util.Arrays;

public enum JobStatus {
    QUEUED("queued", false),
    RUNNING("running", false),
    DONE("done", true),
    FAILED("failed", true);

    private final String value;
    private final boolean terminal;

    JobStatus(String value, boolean terminal) {
        this.value = value;
        this.terminal = terminal;
    }

    public String value() {
        return value;
    }

    public boolean terminal() {
        return terminal;
    }

    public static boolean isTerminal(String value) {
        return Arrays.stream(values()).anyMatch(status -> status.value.equals(value) && status.terminal);
    }

    public static boolean isKnown(String value) {
        return Arrays.stream(values()).anyMatch(status -> status.value.equals(value));
    }
}
