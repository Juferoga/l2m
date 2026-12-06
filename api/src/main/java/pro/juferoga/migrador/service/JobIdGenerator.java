package pro.juferoga.migrador.service;

import jakarta.enterprise.context.ApplicationScoped;
import java.time.Instant;
import java.time.ZoneOffset;
import java.time.format.DateTimeFormatter;
import java.security.SecureRandom;
import java.util.HexFormat;

@ApplicationScoped
public class JobIdGenerator {

    public static final String JOB_ID_PATTERN = "^\\d{8}-(?:[0-9a-f]{8}|[0-9a-f]{16})$";
    public static final String PROJECT_ID_PATTERN = "^P\\d{8}-(?:[0-9a-f]{8}|[0-9a-f]{16})$";

    private static final DateTimeFormatter DAY = DateTimeFormatter.ofPattern("yyyyMMdd").withZone(ZoneOffset.UTC);
    private static final SecureRandom RANDOM = new SecureRandom();

    public String next(Instant now) {
        byte[] suffix = new byte[8];
        RANDOM.nextBytes(suffix);
        return DAY.format(now) + "-" + HexFormat.of().formatHex(suffix);
    }

    public String nextProject(Instant now) {
        return "P" + next(now);
    }
}
