       IDENTIFICATION DIVISION.
       PROGRAM-ID. TABLAVAL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-I            PIC 9(2) VALUE ZERO.
       01  WS-PENDIENTES   PIC 9(2) VALUE ZERO.
       01  WS-UNIDADES     PIC 9(4) VALUE ZERO.
       01  WS-NOTAS        PIC 9(4) VALUE ZERO.
       01  WS-IMPORTE      PIC 9(5)V99 VALUE ZERO.
       01  WS-DIGITOS      PIC 9(3) VALUE ZERO.
       01  WS-VENTAS.
           05  WS-VENTA OCCURS 7 TIMES.
               10  WS-ESTADO   PIC X VALUE "P".
               10  WS-CODIGO   PIC X(4) VALUE "AB".
               10  WS-CANT     PIC 9(3) VALUE 5.
               10  WS-PRECIO   PIC 9(3)V99 VALUE 1.25.
               10  WS-NOTA     PIC 9(2).
       01  WS-TABLA.
           05  WS-DIGITO   PIC 9 OCCURS 5 TIMES VALUE 3.
       PROCEDURE DIVISION.
           MOVE "C" TO WS-ESTADO(3)
           MOVE 10 TO WS-CANT(6)
           MOVE 7 TO WS-DIGITO(2)
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 7
               IF WS-ESTADO(WS-I) = "P"
                   ADD 1 TO WS-PENDIENTES
               END-IF
               ADD WS-CANT(WS-I) TO WS-UNIDADES
               ADD WS-NOTA(WS-I) TO WS-NOTAS
               COMPUTE WS-IMPORTE = WS-IMPORTE
                   + WS-PRECIO(WS-I) * WS-CANT(WS-I)
               DISPLAY WS-I " [" WS-ESTADO(WS-I) "] [" WS-CODIGO(WS-I)
                   "] " WS-CANT(WS-I) " " WS-PRECIO(WS-I)
                   " " WS-NOTA(WS-I)
           END-PERFORM
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 5
               ADD WS-DIGITO(WS-I) TO WS-DIGITOS
           END-PERFORM
           DISPLAY "PENDIENTES " WS-PENDIENTES
           DISPLAY "UNIDADES " WS-UNIDADES
           DISPLAY "NOTAS " WS-NOTAS
           DISPLAY "IMPORTE " WS-IMPORTE
           DISPLAY "DIGITOS " WS-DIGITOS
           STOP RUN.
