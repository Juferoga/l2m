       IDENTIFICATION DIVISION.
       PROGRAM-ID. SEMANA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-I              PIC 9 VALUE ZERO.
       01  WS-PENDIENTES     PIC 9 VALUE ZERO.
       01  WS-SEMANA.
           05  WS-VENTA OCCURS 7 TIMES.
               10  WS-ESTADO     PIC X VALUE "P".
               10  WS-CODIGO     PIC X(4) VALUE "AB".
               10  WS-CANT       PIC 9(3) VALUE 5.
               10  WS-PRECIO     PIC S9(3)V99 VALUE -1.25.
               10  WS-NOTA       PIC 9(2).
       01  WS-TABLA.
           05  WS-DIGITO     PIC 9 OCCURS 5 TIMES VALUE 3.
       PROCEDURE DIVISION.
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 7
               IF WS-ESTADO(WS-I) = "P"
                   ADD 1 TO WS-PENDIENTES
               END-IF
           END-PERFORM
           DISPLAY WS-PENDIENTES " " WS-CODIGO(1) WS-CANT(2)
           DISPLAY WS-PRECIO(3) " " WS-NOTA(4) " " WS-DIGITO(5)
           STOP RUN.
