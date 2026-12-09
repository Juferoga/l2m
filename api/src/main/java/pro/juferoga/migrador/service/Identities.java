package pro.juferoga.migrador.service;

import io.vertx.core.http.HttpServerRequest;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.exception.ForbiddenException;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.UnauthenticatedException;
import pro.juferoga.migrador.model.AppUser;
import pro.juferoga.migrador.model.Identity;
import pro.juferoga.migrador.model.ReadScope;
import pro.juferoga.migrador.model.Role;

@ApplicationScoped
public class Identities {

    public static final String NAME_HEADER = "Remote-Name";
    public static final int MAX_NAME = 100;

    private final Owners owners;
    private final UserDirectory directory;
    private final boolean required;
    private final Role anonymousRole;

    @Inject
    public Identities(Owners owners, UserDirectory directory, MigradorConfig config) {
        this(owners, directory, config.authRequired(), anonymousRole(config.anonymousRole()));
    }

    public Identities(Owners owners, UserDirectory directory, boolean required, Role anonymousRole) {
        this.owners = owners;
        this.directory = directory;
        this.required = required;
        this.anonymousRole = anonymousRole;
    }

    public static Role anonymousRole(String text) {
        return Role.parse(text).orElseThrow(() -> new IllegalStateException(
                "MIGRADOR_ANONYMOUS_ROLE debe ser admin | migrador | auditor"));
    }

    public Identity of(HttpServerRequest request) {
        if (request == null) {
            return resolve(null, null, null);
        }
        return identity(owners.of(request), request.getHeader(NAME_HEADER));
    }

    public Identity resolve(String peer, String remoteUser, String remoteName) {
        return identity(owners.resolve(peer, remoteUser), remoteName);
    }

    private Identity identity(String owner, String remoteName) {
        String email = UserDirectory.normalize(owner);
        if (Owners.ANONYMOUS.equals(email)) {
            if (required) {
                throw new UnauthenticatedException();
            }
            return new Identity(Owners.ANONYMOUS, anonymousRole, false, null);
        }
        AppUser user = directory.resolve(email, displayName(remoteName));
        return new Identity(email, user.role(), true, user.displayName());
    }

    public boolean required() {
        return required;
    }

    public boolean authenticatedOrOptional(HttpServerRequest request) {
        return !required || !Owners.ANONYMOUS.equals(UserDirectory.normalize(owners.of(request)));
    }

    public static Identity requireWriter(Identity identity) {
        if (!identity.role().canWrite()) {
            throw new ForbiddenException("Tu rol (" + identity.role().value() + ") no puede crear migraciones");
        }
        return identity;
    }

    public static Identity requireAdmin(Identity identity) {
        if (!identity.admin()) {
            throw new ForbiddenException("Solo un admin puede administrar usuarios");
        }
        return identity;
    }

    public static ReadScope scope(String scope, Identity identity) {
        if (scope == null || scope.isBlank() || "mine".equals(scope.strip())) {
            return ReadScope.OWN;
        }
        if (!"all".equals(scope.strip())) {
            throw new InvalidRequestException("scope: debe ser mine | all");
        }
        if (!identity.role().canReadAll()) {
            throw new ForbiddenException("Tu rol (" + identity.role().value() + ") solo puede ver sus propios trabajos");
        }
        return ReadScope.ALL;
    }

    static String displayName(String raw) {
        if (raw == null) {
            return null;
        }
        StringBuilder clean = new StringBuilder();
        raw.strip().codePoints().filter(point -> !Character.isISOControl(point)).limit(MAX_NAME)
                .forEach(clean::appendCodePoint);
        String value = clean.toString().strip();
        return value.isEmpty() ? null : value;
    }
}
