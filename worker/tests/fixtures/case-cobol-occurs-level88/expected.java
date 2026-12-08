package app.migrated;

import java.math.BigDecimal;
import java.math.RoundingMode;
import java.util.Arrays;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Tabla88 implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Tabla88.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private int wsTotalPedidos = 6;
        private int wsI = 0;
        private String[] wsCodigo = new String[6];
        private String[] wsCanal = new String[6];
        private int[] wsPrioridad = new int[6];
        private int[] wsCantidad = new int[6];
        private BigDecimal[] wsPrecio = new BigDecimal[6];
        private BigDecimal[] wsImporte = new BigDecimal[6];
        private String[] wsEstado = new String[6];
        private int wsAceptados = 0;
        private int wsRechazados = 0;
        private int wsUrgentes = 0;
        private int wsUnidadesWeb = 0;
        private int wsUnidadesTienda = 0;
        private BigDecimal wsTotal = BigDecimal.ZERO;
        private BigDecimal wsRecargo = BigDecimal.ZERO;
        private String wsMotivo = "                    ";

        {
            Arrays.fill(wsCodigo, "");
            Arrays.fill(wsCanal, "");
            Arrays.fill(wsPrecio, BigDecimal.ZERO);
            Arrays.fill(wsImporte, BigDecimal.ZERO);
            Arrays.fill(wsEstado, "");
        }

        void run(String... args) {
            principal();
        }

        private void principal() {
            cargar();
            for (wsI = 1; wsI <= wsTotalPedidos; wsI++) {
                procesar();
            }
            resumen();
        }

        private void cargar() {
            wsCodigo[0] = "P001";
            wsCanal[0] = "W";
            wsPrioridad[0] = 2;
            wsCantidad[0] = 3;
            wsPrecio[0] = new BigDecimal("1250.50");
            wsCodigo[1] = "P002";
            wsCanal[1] = "T";
            wsPrioridad[1] = 5;
            wsCantidad[1] = 10;
            wsPrecio[1] = new BigDecimal("200.00");
            wsCodigo[2] = "P003";
            wsCanal[2] = "K";
            wsPrioridad[2] = 1;
            wsCantidad[2] = 4;
            wsPrecio[2] = new BigDecimal("99.50");
            wsCodigo[3] = "P004";
            wsCanal[3] = "W";
            wsPrioridad[3] = 4;
            wsCantidad[3] = 0;
            wsPrecio[3] = new BigDecimal("80.00");
            wsCodigo[4] = "P005";
            wsCanal[4] = "X";
            wsPrioridad[4] = 2;
            wsCantidad[4] = 2;
            wsPrecio[4] = new BigDecimal("10.00");
            wsCodigo[5] = "P006";
            wsCanal[5] = "W";
            wsPrioridad[5] = 9;
            wsCantidad[5] = 500;
            wsPrecio[5] = new BigDecimal("9999.99");
            for (wsI = 1; wsI <= wsTotalPedidos; wsI++) {
                wsEstado[wsI - 1] = "P";
                wsImporte[wsI - 1] = BigDecimal.ZERO;
            }
        }

        private void procesar() {
            if (wsCantidad[wsI - 1] == 0) {
                wsMotivo = "SIN CANTIDAD        ";
                rechazar();
                return;
            }
            if (!("W".equals(wsCanal[wsI - 1]) || ("T".equals(wsCanal[wsI - 1]) || "K".equals(wsCanal[wsI - 1])))) {
                wsMotivo = "CANAL INVALIDO      ";
                rechazar();
                return;
            }
            if (BigDecimal.valueOf(wsCantidad[wsI - 1]).multiply(wsPrecio[wsI - 1]).compareTo(BigDecimal.valueOf(1000000)) < 0 && BigDecimal.valueOf(wsCantidad[wsI - 1]).multiply(wsPrecio[wsI - 1]).compareTo(BigDecimal.valueOf(-1000000)) > 0) {
                wsImporte[wsI - 1] = fitPic(BigDecimal.valueOf(wsCantidad[wsI - 1]).multiply(wsPrecio[wsI - 1]), 6, false);
            } else {
                wsMotivo = "DESBORDE            ";
                rechazar();
                return;
            }
            if ("W".equals(wsCanal[wsI - 1])) {
                wsUnidadesWeb = (int) fitInt(wsUnidadesWeb + wsCantidad[wsI - 1], 5, false);
            } else if ("T".equals(wsCanal[wsI - 1]) || "K".equals(wsCanal[wsI - 1])) {
                wsUnidadesTienda = (int) fitInt(wsUnidadesTienda + wsCantidad[wsI - 1], 5, false);
            } else {
                logger.info("CANAL SIN CLASIFICAR");
            }
            if (wsPrioridad[wsI - 1] >= 1 && wsPrioridad[wsI - 1] <= 3) {
                wsUrgentes = (int) fitInt(wsUrgentes + 1, 3, false);
                wsRecargo = fitPic(wsRecargo.add(wsImporte[wsI - 1].multiply(BigDecimal.valueOf(2)).divide(BigDecimal.valueOf(100), 40, RoundingMode.DOWN)).setScale(2, RoundingMode.DOWN), 6, false);
            }
            wsTotal = fitPic(wsTotal.add(wsImporte[wsI - 1]), 8, false);
            wsEstado[wsI - 1] = "S";
            wsAceptados = (int) fitInt(wsAceptados + 1, 3, false);
            logger.info("PEDIDO {} IMPORTE {}", wsCodigo[wsI - 1], fmtPic(wsImporte[wsI - 1], 6, 2, false));
        }

        private void rechazar() {
            wsEstado[wsI - 1] = "N";
            wsRechazados = (int) fitInt(wsRechazados + 1, 3, false);
            logger.info("RECHAZADO {} {}", wsCodigo[wsI - 1], wsMotivo.trim());
        }

        private void resumen() {
            for (wsI = 1; wsI <= wsTotalPedidos; wsI++) {
                if ("S".equals(wsEstado[wsI - 1])) {
                    logger.info("{} OK", wsCodigo[wsI - 1]);
                } else if ("N".equals(wsEstado[wsI - 1])) {
                    logger.info("{} RECHAZADO", wsCodigo[wsI - 1]);
                } else {
                    logger.info("{} PENDIENTE", wsCodigo[wsI - 1]);
                }
            }
            logger.info("ACEPTADOS: {}", fmtPic(BigDecimal.valueOf(wsAceptados), 3, 0, false));
            logger.info("RECHAZADOS: {}", fmtPic(BigDecimal.valueOf(wsRechazados), 3, 0, false));
            logger.info("URGENTES: {}", fmtPic(BigDecimal.valueOf(wsUrgentes), 3, 0, false));
            logger.info("UNIDADES WEB: {}", fmtPic(BigDecimal.valueOf(wsUnidadesWeb), 5, 0, false));
            logger.info("UNIDADES TIENDA: {}", fmtPic(BigDecimal.valueOf(wsUnidadesTienda), 5, 0, false));
            logger.info("TOTAL: {}", fmtPic(wsTotal, 8, 2, false));
            logger.info("RECARGO: {}", fmtPic(wsRecargo, 6, 2, false));
        }

        private static BigDecimal fitPic(BigDecimal value, int digits, boolean signed) {
            BigDecimal kept = value.remainder(BigDecimal.TEN.pow(digits));
            return signed ? kept : kept.abs();
        }

        private static long fitInt(long value, int digits, boolean signed) {
            long kept = value % (long) Math.pow(10, digits);
            return signed ? kept : Math.abs(kept);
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
