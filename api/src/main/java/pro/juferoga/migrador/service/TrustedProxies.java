package pro.juferoga.migrador.service;

import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.net.InetAddress;
import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import org.eclipse.microprofile.config.inject.ConfigProperty;

@ApplicationScoped
public class TrustedProxies {

    private record Range(byte[] network, int bits) {
    }

    private final List<Range> ranges;

    @Inject
    public TrustedProxies(@ConfigProperty(name = "quarkus.http.proxy.trusted-proxies") Optional<List<String>> entries) {
        this(entries.orElse(List.of()));
    }

    public TrustedProxies(List<String> entries) {
        List<Range> parsed = new ArrayList<>();
        for (String entry : entries) {
            Range range = parse(entry);
            if (range != null) {
                parsed.add(range);
            }
        }
        this.ranges = List.copyOf(parsed);
    }

    public boolean trusts(String address) {
        Optional<InetAddress> ip = IpAddresses.literal(address);
        if (ip.isEmpty()) {
            return false;
        }
        byte[] bytes = ip.get().getAddress();
        for (Range range : ranges) {
            if (matches(range, bytes)) {
                return true;
            }
        }
        return false;
    }

    private static Range parse(String entry) {
        if (entry == null || entry.isBlank()) {
            return null;
        }
        String text = entry.strip();
        int slash = text.indexOf('/');
        String host = slash < 0 ? text : text.substring(0, slash);
        Optional<InetAddress> ip = IpAddresses.literal(host);
        if (ip.isEmpty()) {
            return null;
        }
        byte[] network = ip.get().getAddress();
        int max = network.length * 8;
        int bits = max;
        if (slash >= 0) {
            try {
                bits = Integer.parseInt(text.substring(slash + 1));
            } catch (NumberFormatException exception) {
                return null;
            }
            if (bits < 0 || bits > max) {
                return null;
            }
        }
        return new Range(network, bits);
    }

    private static boolean matches(Range range, byte[] address) {
        if (address.length != range.network().length) {
            return false;
        }
        int full = range.bits() / 8;
        for (int i = 0; i < full; i++) {
            if (address[i] != range.network()[i]) {
                return false;
            }
        }
        int rest = range.bits() % 8;
        if (rest == 0) {
            return true;
        }
        int mask = (0xFF << (8 - rest)) & 0xFF;
        return (address[full] & mask) == (range.network()[full] & mask);
    }
}
