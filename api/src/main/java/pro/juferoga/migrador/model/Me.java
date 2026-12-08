package pro.juferoga.migrador.model;

public record Me(String user, Role role, boolean authenticated, String displayName, boolean revealEmails,
        Journeys journeys) {

    public static Me of(Identity identity, boolean revealEmails, JourneyState tour) {
        return new Me(identity.user(), identity.role(), identity.authenticated(), identity.displayName(), revealEmails,
                new Journeys(tour));
    }
}
