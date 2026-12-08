import type { MigrationReport } from '../../core/models';

export const DEMO_SOURCE = `       CALCULA-LIQUIDACION.
           MOVE ZERO TO WS-RETENCION
           IF WS-BASE = ZERO
               GO TO FIN-LIQUIDACION
           END-IF
           COMPUTE WS-TOTAL = WS-BASE * 1.19
           IF WS-TOTAL > 1000000
               PERFORM APLICA-RETENCION
           ELSE
               MOVE WS-TOTAL TO WS-NETO
           END-IF
           DISPLAY 'NETO: ' WS-NETO.
       FIN-LIQUIDACION.
           EXIT.`;

export const DEMO_OUTPUT = `private void calculaLiquidacion() {
    wsRetencion = BigDecimal.ZERO;
    if (wsBase.compareTo(BigDecimal.ZERO) == 0) {
        // TODO(legacy2modern): COBOL-GOTO (linea 4) GO TO FIN-LIQUIDACION
        //   sin el salto, el flujo sigue de largo; revisar si corresponde return o break
    }
    wsTotal = fitPic(wsBase.multiply(new BigDecimal("1.19")).setScale(2, RoundingMode.DOWN), 9, false);
    if (wsTotal.compareTo(BigDecimal.valueOf(1000000)) > 0) {
        aplicaRetencion();
    } else {
        wsNeto = wsTotal;
    }
    logger.info("NETO: {}", fmtPic(wsNeto, 9, 2, false));
}

private void finLiquidacion() {
}`;

export const DEMO_REPORT: Pick<MigrationReport, 'rulesApplied' | 'warnings'> = {
  rulesApplied: [
    { id: 'COBOL-PARAGRAPH', title: 'Párrafos y secciones a métodos', count: 3, lines: [1, 13, 14] },
    { id: 'COBOL-MOVE', title: 'MOVE / SET / INITIALIZE a asignación', count: 2, lines: [2, 10] },
    { id: 'COBOL-IF', title: 'IF / ELSE / END-IF a if/else', count: 2, lines: [3, 7] },
    { id: 'COBOL-ARITH', title: 'Aritmética COBOL a expresiones', count: 1, lines: [6] },
    { id: 'COBOL-PERFORM', title: 'PERFORM a llamadas y ciclos', count: 1, lines: [8] },
    { id: 'COBOL-DISPLAY', title: 'DISPLAY a logger', count: 1, lines: [12] },
  ],
  warnings: [{ line: 4, code: 'COBOL-GOTO', severity: 'blocking', message: 'GO TO no se tradujo porque saltar a otro párrafo no tiene equivalente estructurado; el código generado sigue de largo con la instrucción siguiente, así que revise si corresponde un return o un break' }],
};

export const DEMO_PINNED_LINE = 10;
