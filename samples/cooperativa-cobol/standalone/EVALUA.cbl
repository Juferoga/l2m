       IDENTIFICATION DIVISION.
       PROGRAM-ID. EVALUA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-PUNTAJE          PIC 9(3) VALUE ZERO.
       01  WS-PLAZO            PIC 99 VALUE ZERO.
       01  WS-TIPO             PIC X VALUE SPACE.
       01  WS-I                PIC 9 VALUE ZERO.
       PROCEDURE DIVISION.
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 4
              COMPUTE WS-PUNTAJE = WS-I * 230
              EVALUATE TRUE
                 WHEN WS-PUNTAJE > 800
                    DISPLAY "RIESGO BAJO"
                 WHEN WS-PUNTAJE > 500
                    DISPLAY "RIESGO MEDIO"
                 WHEN OTHER
                    DISPLAY "RIESGO ALTO"
              END-EVALUATE
           END-PERFORM
           MOVE 18 TO WS-PLAZO
           EVALUATE WS-PLAZO
              WHEN 1 THRU 12
                 DISPLAY "CORTO PLAZO"
              WHEN 13 THRU 36
                 DISPLAY "MEDIANO PLAZO"
              WHEN OTHER
                 DISPLAY "LARGO PLAZO"
           END-EVALUATE
           MOVE "C" TO WS-TIPO
           EVALUATE WS-TIPO
              WHEN "A"
                 DISPLAY "AHORRO"
              WHEN "C"
                 DISPLAY "CREDITO"
              WHEN OTHER
                 DISPLAY "OTRO"
           END-EVALUATE
           STOP RUN.
