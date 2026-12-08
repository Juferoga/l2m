       IDENTIFICATION DIVISION.
       PROGRAM-ID. SALTOS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-I          PIC 9(2) VALUE 0.
       01  WS-SUM        PIC 9(4) VALUE 0.
       01  WS-N          PIC 9(2) VALUE 0.
       01  WS-PASO       PIC 9(2) VALUE 0.
       01  WS-COD        PIC 9(2) VALUE 2.
       01  WS-TABLA.
           05  WS-ELEM   PIC 9(2) OCCURS 5 TIMES.
       01  WS-SEC-CNT    PIC 9(2) VALUE 0.
       PROCEDURE DIVISION.
       PRINCIPAL.
           MOVE 10 TO WS-ELEM (1)
           MOVE 20 TO WS-ELEM (2)
           MOVE 30 TO WS-ELEM (3)
           MOVE 40 TO WS-ELEM (4)
           MOVE 50 TO WS-ELEM (5)
           GO TO ADELANTE
           DISPLAY "MUERTO".
       OMITIDO.
           DISPLAY "NO-DEBE-SALIR".
       ADELANTE.
           DISPLAY "ADELANTE-OK".
       BUCLE-ATRAS.
           ADD 1 TO WS-I
           ADD WS-I TO WS-SUM
           IF WS-I < 4
               GO TO BUCLE-ATRAS
           END-IF
           DISPLAY "SUM=" WS-SUM.
       BUSCAR.
           PERFORM VARYING WS-N FROM 1 BY 1 UNTIL WS-N > 5
               IF WS-ELEM (WS-N) = 30
                   GO TO HALLADO
               END-IF
           END-PERFORM
           DISPLAY "NO-HALLADO"
           GO TO DESPUES-BUSCAR.
       HALLADO.
           DISPLAY "HALLADO=" WS-N.
       DESPUES-BUSCAR.
           PERFORM VARYING WS-N FROM 1 BY 1 UNTIL WS-N > 4
               PERFORM FILTRAR THRU FILTRAR-FIN
           END-PERFORM
           PERFORM RUTEAR THRU RUTEAR-FIN
           PERFORM 100 THRU 200
           PERFORM SEC-A
           PERFORM SEC-B
           PERFORM TERMINAR
           DISPLAY "DESPUES-DE-STOP-NO"
           STOP RUN.
       FILTRAR.
           IF WS-N = 2
               GO TO FILTRAR-FIN
           END-IF
           ADD 1 TO WS-PASO
           IF WS-PASO = 1
               GO TO FILTRAR
           END-IF
           DISPLAY "FILTRO=" WS-N ":" WS-PASO.
       FILTRAR-FIN.
           EXIT.
       RUTEAR.
           EVALUATE WS-COD
               WHEN 1
                   GO TO RUTA-UNO
               WHEN 2
                   GO TO RUTA-DOS
               WHEN OTHER
                   GO TO RUTEAR-FIN
           END-EVALUATE.
       RUTA-UNO.
           DISPLAY "RUTA=1"
           GO TO RUTEAR-FIN.
       RUTA-DOS.
           DISPLAY "RUTA=2".
       RUTEAR-FIN.
           EXIT.
       100.
           GO TO 200.
       150.
           DISPLAY "NUM-OMITIDO".
       200.
           DISPLAY "NUM-OK".
       TERMINAR.
           DISPLAY "FIN-PROGRAMA"
           STOP RUN.
       SEC-A SECTION.
           ADD 1 TO WS-SEC-CNT
           IF WS-SEC-CNT < 2
               GO TO SEC-A
           END-IF
           GO TO FIN.
       SEC-A-OMITIDO.
           DISPLAY "SEC-A-NO".
       FIN.
           DISPLAY "SEC-A-FIN=" WS-SEC-CNT.
       SEC-B SECTION.
       SEC-B-1.
           DISPLAY "SEC-B-1"
           PERFORM SEC-B-PAR
           GO TO FIN OF SEC-B.
       SEC-B-PAR.
           DISPLAY "SEC-B-PAR-1"
           EXIT PARAGRAPH
           DISPLAY "SEC-B-PAR-NO".
       SEC-B-OMITIDO.
           DISPLAY "SEC-B-NO".
       FIN.
           DISPLAY "SEC-B-FIN"
           EXIT SECTION.
       SEC-B-COLA.
           DISPLAY "SEC-B-COLA-NO".
