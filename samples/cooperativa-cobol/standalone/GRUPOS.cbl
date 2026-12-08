       IDENTIFICATION DIVISION.
       PROGRAM-ID. GRUPOS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ORIGEN.
          05 ETIQUETA PIC X(2) VALUE "AB".
          05 DETALLE.
             10 ENTERO PIC 9(3) VALUE 7.
             10 DECIMAL-NEG PIC S99V99 VALUE -12.34.
             10 SIGNO-INI PIC S99 SIGN LEADING VALUE -45.
             10 SIGNO-SEP PIC S9V99 SIGN TRAILING SEPARATE
                VALUE -0.56.
          05 FILLER PIC X VALUE ":".
          05 FILLER PIC 99 VALUE 5.
       01 COPIA.
          05 PREFIJO PIC XX.
          05 DATOS.
             10 C-ENTERO PIC 999.
             10 C-DECIMAL PIC S99V99.
             10 C-SIGNO PIC S99 SIGN LEADING.
             10 C-SEPARADO PIC S9V99 SIGN TRAILING SEPARATE.
          05 COLA PIC XXX.
       01 ANCHO.
          05 TEXTO-ANCHO PIC X(19).
       01 CORTO.
          05 TEXTO-CORTO PIC XX VALUE "AB".
       01 TABLA.
          05 FILA OCCURS 2 TIMES.
             10 LETRA PIC X VALUE "T".
             10 NUMERO PIC 99 VALUE 10.
       01 POSICION PIC 9 VALUE 2.
       01 TEXTO-SUELTO PIC X(20).
       01 INICIAL VALUE "R042".
          05 MARCA-INICIAL PIC X.
          05 NUMERO-INICIAL PIC 999.
       01 BAJO.
          05 TEXTO-BAJO PIC XX.
       01 REGION-A.
          05 REGISTRO.
             10 CODIGO-A PIC X VALUE "A".
       01 REGION-B.
          05 REGISTRO.
             10 CODIGO-B PIC X VALUE "B".
       PROCEDURE DIVISION.
           DISPLAY "[" ORIGEN "][" DETALLE "]"
           MOVE ORIGEN TO COPIA ANCHO
           DISPLAY "[" COPIA "][" ANCHO "]"
           DISPLAY C-ENTERO "|" C-DECIMAL "|" C-SIGNO "|"
                   C-SEPARADO
           IF ORIGEN = ANCHO AND COPIA = ORIGEN
               DISPLAY "IGUALES"
           END-IF
           ADD 1 TO C-ENTERO
           MOVE -0.01 TO C-SEPARADO
           DISPLAY "[" COPIA "]"
           IF COPIA > ORIGEN AND "AB" < ORIGEN
               DISPLAY "ORDEN"
           END-IF
           MOVE ANCHO TO CORTO
           MOVE CORTO TO COPIA
           MOVE COPIA TO TEXTO-SUELTO
           DISPLAY "[" COPIA "][" TEXTO-SUELTO "]"
           IF COPIA = "AB" AND "AB" = COPIA
               DISPLAY "RELLENO"
           END-IF
           EVALUATE COPIA
               WHEN "AB" DISPLAY "EVALUATE"
               WHEN OTHER DISPLAY "ERROR"
           END-EVALUATE
           MOVE ALL "XY" TO ANCHO
           IF ANCHO = ALL "XY" DISPLAY "[" ANCHO "]" END-IF
           MOVE ZERO TO COPIA
           IF COPIA IS ZERO AND COPIA IS NUMERIC
               DISPLAY "[" COPIA "]"
           END-IF
           MOVE DETALLE TO ORIGEN CORTO
           DISPLAY "[" ORIGEN "][" CORTO "]"
           MOVE "Q25" TO FILA(POSICION)
           DISPLAY "[" TABLA "][" FILA(POSICION) "]"
           ADD 1 TO NUMERO(POSICION)
           DISPLAY "[" TABLA "]"
           DISPLAY "[" INICIAL "]"
           ADD 1 TO NUMERO-INICIAL
           DISPLAY "[" INICIAL "]"
           MOVE LOW-VALUES TO BAJO
           IF BAJO < SPACES AND BAJO = LOW-VALUES
               DISPLAY "VALOR BAJO"
           END-IF
           DISPLAY "[" REGISTRO OF REGION-A "]["
                   REGISTRO OF REGION-B "]"
           MOVE REGISTRO OF REGION-A TO REGISTRO IN REGION-B
           DISPLAY "[" REGISTRO OF REGION-B "]"
           STOP RUN.
