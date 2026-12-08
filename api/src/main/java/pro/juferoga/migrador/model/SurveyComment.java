package pro.juferoga.migrador.model;

import java.time.LocalDate;

public record SurveyComment(LocalDate on, int score, String text) {
}
