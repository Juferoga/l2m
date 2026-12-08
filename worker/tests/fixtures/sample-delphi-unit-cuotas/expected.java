package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.stereotype.Service;

@Service
public class Cuotas {

    private static final Logger logger = LoggerFactory.getLogger(Cuotas.class);

    public BigDecimal monthlyPayment(BigDecimal principal, int months) {
        return new Execution().monthlyPayment(principal, months);
    }

    public boolean isEligible(int score) {
        return new Execution().isEligible(score);
    }

    private final class Execution {

        private static final int BASE_FEE = 15000;

        public BigDecimal monthlyPayment(BigDecimal principal, int months) {
            BigDecimal result = BigDecimal.ZERO;
            if (months <= 0) {
                return BigDecimal.ZERO;
            }
            result = principal.divide(BigDecimal.valueOf(months), 42, RoundingMode.DOWN).add(BigDecimal.valueOf(BASE_FEE)).setScale(4, RoundingMode.HALF_UP);
            return result;
        }

        public boolean isEligible(int score) {
            return score >= 650 && score <= 850;
        }
    }
}
