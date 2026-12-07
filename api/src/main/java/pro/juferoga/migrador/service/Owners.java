package pro.juferoga.migrador.service;

import io.vertx.core.http.HttpConnection;
import io.vertx.core.http.HttpServerRequest;
import io.vertx.core.net.SocketAddress;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.util.Optional;
import java.util.regex.Pattern;

@ApplicationScoped
public class Owners {

    public static final String ANONYMOUS = "anonymous";
    public static final String HEADER = "Remote-User";
    public static final int MAX_LENGTH = 100;

    private static final Pattern VALID = Pattern.compile("^[A-Za-z0-9._@+-]{1," + MAX_LENGTH + "}$");

    private final TrustedProxies proxies;
    private final IdTokens tokens;

    @Inject
    public Owners(TrustedProxies proxies, IdTokens tokens) {
        this.proxies = proxies;
        this.tokens = tokens;
    }

    public Owners(TrustedProxies proxies) {
        this(proxies, IdTokens.disabled());
    }

    public String of(HttpServerRequest request) {
        if (request == null) {
            return ANONYMOUS;
        }
        return resolve(peer(request), request.getHeader(HEADER), request.getHeader(IdTokens.HEADER));
    }

    public String resolve(String peer, String remoteUser) {
        return resolve(peer, remoteUser, null);
    }

    public String resolve(String peer, String remoteUser, String idToken) {
        if (!proxies.trusts(peer)) {
            return ANONYMOUS;
        }
        if (!tokens.enabled()) {
            return remoteUser == null ? ANONYMOUS : valid(remoteUser.strip());
        }
        Optional<String> email = tokens.email(idToken);
        if (email.isEmpty() || remoteUser != null && !remoteUser.strip().equalsIgnoreCase(email.get())) {
            return ANONYMOUS;
        }
        return valid(email.get());
    }

    private static String valid(String user) {
        return VALID.matcher(user).matches() ? user : ANONYMOUS;
    }

    public static String tag(String owner) {
        return Hashing.sha256Hex(owner == null ? ANONYMOUS : owner).substring(0, 16);
    }

    static String peer(HttpServerRequest request) {
        HttpConnection connection = request.connection();
        SocketAddress address = connection == null ? null : connection.remoteAddress();
        if (address == null) {
            address = request.remoteAddress();
        }
        return address == null ? null : address.hostAddress();
    }
}
