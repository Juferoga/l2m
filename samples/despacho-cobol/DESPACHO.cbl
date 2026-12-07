       IDENTIFICATION DIVISION.
       PROGRAM-ID. DESPACHO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY OPERANDOS.
       01  WS-OPERACION            PIC X(8) VALUE "SUMAR".
       01  WS-RUTINA               PIC X(8).
       01  WS-TABLA.
           05  WS-NOMBRE           PIC X(8) OCCURS 3 TIMES.
       01  WS-I                    PIC 9.
       01  WS-R-ED                 PIC -ZZZ,ZZ9.
       PROCEDURE DIVISION.
       0000-PRINCIPAL.
           DISPLAY "DESPACHO FICTICIO"
           MOVE 120 TO CAL-A
           MOVE 45 TO CAL-B
           CALL WS-OPERACION USING CALCULO
           MOVE CAL-R TO WS-R-ED
           DISPLAY WS-OPERACION WS-R-ED
           MOVE "RESTAR" TO WS-OPERACION
           CALL WS-OPERACION USING CALCULO
           MOVE CAL-R TO WS-R-ED
           DISPLAY WS-OPERACION WS-R-ED
           MOVE "RESTAR" TO WS-NOMBRE (1)
           MOVE "DOBLAR" TO WS-NOMBRE (2)
           MOVE "SUMAR" TO WS-NOMBRE (3)
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 3
               MOVE WS-NOMBRE (WS-I) TO WS-RUTINA
               MOVE CAL-R TO CAL-A
               CALL WS-RUTINA USING CALCULO
               MOVE CAL-R TO WS-R-ED
               DISPLAY WS-RUTINA WS-R-ED
           END-PERFORM
           DISPLAY "FIN DEL DESPACHO"
           STOP RUN.
