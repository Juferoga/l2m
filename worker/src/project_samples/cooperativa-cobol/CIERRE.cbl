       IDENTIFICATION DIVISION.
       PROGRAM-ID. CIERRE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY PARAMS.
       01  WS-I                    PIC 9 VALUE ZERO.
       01  WS-NETO                 PIC S9(7)V99 VALUE ZERO.
       01  WS-TOTAL                PIC 9(9)V99 VALUE ZERO.
       01  WS-NETO-ED              PIC -Z,ZZZ,ZZ9.99.
       01  WS-TOTAL-ED             PIC ZZZ,ZZZ,ZZ9.99.
       01  WS-SEGMENTO             PIC X(10) VALUE SPACES.
       LINKAGE SECTION.
       COPY SOCIO.
       PROCEDURE DIVISION USING TABLA-SOCIOS.
       0000-CIERRE.
           DISPLAY "REPORTE DE CIERRE"
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > NUM-SOCIOS
              COMPUTE WS-NETO = SOC-AHORRO (WS-I) + SOC-INTERES (WS-I)
                  - CUOTA-MANEJO
              EVALUATE SOC-CATEGORIA (WS-I)
                 WHEN "A"
                    MOVE "ORO" TO WS-SEGMENTO
                 WHEN "B"
                    MOVE "PLATA" TO WS-SEGMENTO
                 WHEN OTHER
                    MOVE "BASICO" TO WS-SEGMENTO
              END-EVALUATE
              ADD WS-NETO TO WS-TOTAL
              MOVE WS-NETO TO WS-NETO-ED
              DISPLAY SOC-ID (WS-I) " " WS-SEGMENTO " " WS-NETO-ED
           END-PERFORM
           MOVE WS-TOTAL TO WS-TOTAL-ED
           DISPLAY "TOTAL NETO: " WS-TOTAL-ED
           GOBACK.
