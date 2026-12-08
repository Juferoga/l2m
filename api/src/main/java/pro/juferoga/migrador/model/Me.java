package pro.juferoga.migrador.model;

public record Me(String user, Role role, boolean authenticated, String displayName, boolean revealEmails,
        Journeys journeys, Surveys surveys) {

    public static Me of(Identity identity, boolean revealEmails, JourneyState tour, SurveyState ces) {
        return new Me(identity.user(), identity.role(), identity.authenticated(), identity.displayName(), revealEmails,
                new Journeys(tour), new Surveys(ces));
    }
}
