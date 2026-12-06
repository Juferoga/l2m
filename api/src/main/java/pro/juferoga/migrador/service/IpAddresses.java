package pro.juferoga.migrador.service;

import java.net.Inet6Address;
import java.net.InetAddress;
import java.net.UnknownHostException;
import java.util.HexFormat;
import java.util.Optional;
import java.util.regex.Pattern;

public final class IpAddresses {

    private static final Pattern IPV4 = Pattern.compile("^\\d{1,3}(\\.\\d{1,3}){3}$");
    private static final Pattern IPV6 = Pattern.compile("^[0-9A-Fa-f:.]*:[0-9A-Fa-f:.]*$");

    private IpAddresses() {
    }

    public static Optional<InetAddress> literal(String value) {
        if (value == null) {
            return Optional.empty();
        }
        String text = value.strip();
        if (text.startsWith("[") && text.endsWith("]")) {
            text = text.substring(1, text.length() - 1);
        }
        int zone = text.indexOf('%');
        if (zone >= 0) {
            text = text.substring(0, zone);
        }
        if (!IPV4.matcher(text).matches() && !IPV6.matcher(text).matches()) {
            return Optional.empty();
        }
        try {
            return Optional.of(InetAddress.getByName(text));
        } catch (UnknownHostException exception) {
            return Optional.empty();
        }
    }

    public static String clientKey(String address) {
        if (address == null || address.isBlank()) {
            return "unknown";
        }
        Optional<InetAddress> parsed = literal(address);
        if (parsed.isEmpty()) {
            return address;
        }
        InetAddress ip = parsed.get();
        if (ip instanceof Inet6Address) {
            byte[] prefix = new byte[8];
            System.arraycopy(ip.getAddress(), 0, prefix, 0, 8);
            return "v6:" + HexFormat.of().formatHex(prefix) + "/64";
        }
        return ip.getHostAddress();
    }
}
