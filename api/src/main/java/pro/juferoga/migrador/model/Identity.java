package pro.juferoga.migrador.model;

public record Identity(String user, Role role, boolean authenticated, String displayName) {

    public boolean admin() {
        return role == Role.ADMIN;
    }
}
