       IDENTIFICATION DIVISION.
       PROGRAM-ID. CARGA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-I                    PIC 9(3) VALUE ZERO.
       01  WS-SALDO                PIC S9(7)V99 VALUE ZERO.
       01  WS-TASA                 PIC 9V9999 VALUE 0.0125.
       01  WS-INTERES              PIC 9(7)V99 VALUE ZERO.
       01  WS-TOTAL                PIC 9(9)V99 VALUE ZERO.
       01  WS-LOTE                 PIC X(20) VALUE "LOTE @@N@@".
       01  WS-SEGMENTO             PIC X(10) VALUE SPACES.
       PROCEDURE DIVISION.
       0000-PRINCIPAL.
           DISPLAY "INICIO " WS-LOTE
           MOVE 1500.50 TO WS-SALDO
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 12
              COMPUTE WS-INTERES = WS-SALDO * WS-TASA
              ADD WS-INTERES TO WS-SALDO
              ADD WS-INTERES TO WS-TOTAL
              EVALUATE TRUE
                 WHEN WS-SALDO > 5000
                    MOVE "ORO" TO WS-SEGMENTO
                 WHEN WS-SALDO > 2000
                    MOVE "PLATA" TO WS-SEGMENTO
                 WHEN OTHER
                    MOVE "BASICO" TO WS-SEGMENTO
              END-EVALUATE
              IF WS-I = 6
                 DISPLAY "MITAD " WS-SALDO " " WS-SEGMENTO
              ELSE
                 DISPLAY "MES " WS-I " " WS-SALDO
              END-IF
           END-PERFORM
           PERFORM 1000-CIERRE
           STOP RUN.
       1000-CIERRE.
           DISPLAY "TOTAL INTERES: " WS-TOTAL
           IF WS-TOTAL > 100
              DISPLAY "CIERRE ALTO"
           END-IF.
