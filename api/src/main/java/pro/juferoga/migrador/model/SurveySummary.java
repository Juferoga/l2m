package pro.juferoga.migrador.model;

import com.fasterxml.jackson.annotation.JsonInclude;
import java.util.List;

public record SurveySummary(int version, long responses, long dismissed,
        @JsonInclude(JsonInclude.Include.ALWAYS) Double score,
        @JsonInclude(JsonInclude.Include.ALWAYS) Double easy,
        @JsonInclude(JsonInclude.Include.ALWAYS) List<Long> distribution,
        List<SurveyPair> pairs, List<SurveyComment> comments) {
}
