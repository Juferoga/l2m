package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class NominaInteres implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(NominaInteres.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private String wsEmployeeName = "ANA PRUEBA                    ";
        private BigDecimal wsBaseSalary = new BigDecimal("2500000.00");
        private int wsOvertimeHours = 12;
        private BigDecimal wsHourRate = new BigDecimal("15625.50");
        private BigDecimal wsGrossPay = BigDecimal.ZERO;
        private BigDecimal wsDeduction = BigDecimal.ZERO;
        private BigDecimal wsNetPay = BigDecimal.ZERO;
        private int wsCategory = 2;
        private BigDecimal wsPrincipal = new BigDecimal("1000000.00");
        private BigDecimal wsRate = new BigDecimal("0.0125");
        private int wsMonth = 0;
        private BigDecimal wsInterest = BigDecimal.ZERO;

        void run(String... args) {
            mainProc();
        }

        private void mainProc() {
            payroll();
            interest();
            logger.info("PROCESO TERMINADO");
        }

        private void payroll() {
            wsGrossPay = wsBaseSalary.add(BigDecimal.valueOf(wsOvertimeHours).multiply(wsHourRate));
            if (wsCategory == 1) {
                wsDeduction = BigDecimal.valueOf(50000);
            } else if (wsCategory >= 2 && wsCategory <= 3) {
                wsDeduction = BigDecimal.valueOf(120000);
            } else {
                wsDeduction = BigDecimal.ZERO;
            }
            wsNetPay = fitPic(wsGrossPay.subtract(wsDeduction), 9, false);
            if (wsCategory == 2 || wsCategory == 3) {
                logger.info("EMPLEADO SENIOR: {}", wsEmployeeName);
            }
            logger.info("NETO A PAGAR: {}", fmtPic(wsNetPay, 9, 2, false));
        }

        private void interest() {
            for (wsMonth = 1; wsMonth <= 12; wsMonth++) {
                wsInterest = fitPic(wsPrincipal.multiply(wsRate).setScale(2, RoundingMode.HALF_UP), 7, false);
                wsPrincipal = fitPic(wsPrincipal.add(wsInterest), 9, false);
            }
            logger.info("SALDO FINAL: {}", fmtPic(wsPrincipal, 9, 2, false));
        }

        private static BigDecimal fitPic(BigDecimal value, int digits, boolean signed) {
            BigDecimal kept = value.remainder(BigDecimal.TEN.pow(digits));
            return signed ? kept : kept.abs();
        }

        private static String fmtPic(BigDecimal value, int digits, int scale, boolean signed) {
            String text = value.abs().setScale(scale, RoundingMode.DOWN).unscaledValue().toString();
            int width = digits + scale;
            text = "0".repeat(Math.max(0, width - text.length())) + text;
            text = text.substring(text.length() - width);
            if (scale > 0) {
                text = text.substring(0, digits) + "." + text.substring(digits);
            }
            if (!signed) {
                return text;
            }
            return (value.signum() < 0 ? "-" : "+") + text;
        }
    }
}
