package pro.juferoga.migrador.model;

import jakarta.validation.constraints.Max;
import jakarta.validation.constraints.Min;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.constraints.Pattern;
import jakarta.validation.constraints.Size;

public record SurveyAnswer(
        @NotNull @Min(1) @Max(999) Integer version,
        @NotNull @Pattern(regexp = SurveyOutcome.PATTERN) String outcome,
        @Min(1) @Max(7) Integer score,
        @Size(max = SurveyAnswer.MAX_COMMENT) String comment,
        @Size(min = 1, max = 40) String jobId,
        @Size(min = 1, max = 40) String projectId) {

    public static final int MAX_COMMENT = 500;
}
