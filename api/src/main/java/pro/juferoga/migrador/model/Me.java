package pro.juferoga.migrador.model;

public record Me(String user, Role role, boolean authenticated, String displayName) {

    public static Me of(Identity identity) {
        return new Me(identity.user(), identity.role(), identity.authenticated(), identity.displayName());
    }
}
