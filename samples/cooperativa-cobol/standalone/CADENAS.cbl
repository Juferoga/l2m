       IDENTIFICATION DIVISION.
       PROGRAM-ID. CADENAS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-NOMBRE        PIC X(10) VALUE "ANA".
       01  WS-APELLIDO      PIC X(10) VALUE "RUIZ PEREZ".
       01  WS-CIUDAD        PIC X(12) VALUE "BOGOTA,COL".
       01  WS-CUENTA        PIC 9(6) VALUE 4521.
       01  WS-SALIDA        PIC X(30) VALUE ALL "*".
       01  WS-CORTA         PIC X(8) VALUE SPACES.
       01  WS-PTR           PIC 99 VALUE 1.
       01  WS-SEP           PIC X VALUE ",".
       01  WS-CSV           PIC X(30) VALUE "uno,dos,,cuatro".
       01  WS-P1            PIC X(8) VALUE SPACES.
       01  WS-P2            PIC X(8) VALUE SPACES.
       01  WS-P3            PIC X(8) VALUE SPACES.
       01  WS-P4            PIC X(8) VALUE SPACES.
       01  WS-P5            PIC X(8) VALUE "INTACTO".
       PROCEDURE DIVISION.
           STRING WS-NOMBRE DELIMITED BY " "
                  " " DELIMITED BY SIZE
                  WS-APELLIDO DELIMITED BY SIZE
                  INTO WS-SALIDA
           END-STRING
           DISPLAY "1 [" WS-SALIDA "]"
           MOVE SPACES TO WS-SALIDA
           STRING "CTA-" WS-CUENTA DELIMITED BY SIZE
                  "/" DELIMITED BY SIZE
                  WS-CIUDAD DELIMITED BY WS-SEP
                  INTO WS-SALIDA
           DISPLAY "2 [" WS-SALIDA "]"
           STRING WS-APELLIDO DELIMITED BY SIZE INTO WS-CORTA
              ON OVERFLOW DISPLAY "DESBORDE"
              NOT ON OVERFLOW DISPLAY "SIN DESBORDE"
           END-STRING
           DISPLAY "3 [" WS-CORTA "]"
           MOVE SPACES TO WS-SALIDA
           MOVE 3 TO WS-PTR
           STRING "AB" DELIMITED BY SIZE INTO WS-SALIDA
              WITH POINTER WS-PTR
           END-STRING
           STRING "CD" "EF" DELIMITED BY SIZE INTO WS-SALIDA
              WITH POINTER WS-PTR
           DISPLAY "4 [" WS-SALIDA "] " WS-PTR
           MOVE "XYZ" TO WS-CORTA
           STRING "12" DELIMITED BY SIZE INTO WS-CORTA
              NOT ON OVERFLOW DISPLAY "SIN DESBORDE 2"
           END-STRING
           DISPLAY "5 [" WS-CORTA "]"
           MOVE 40 TO WS-PTR
           STRING "Q" DELIMITED BY SIZE INTO WS-CORTA
              WITH POINTER WS-PTR
              ON OVERFLOW DISPLAY "PUNTERO FUERA"
           END-STRING
           DISPLAY "6 [" WS-CORTA "]"
           UNSTRING WS-CSV DELIMITED BY ","
              INTO WS-P1 WS-P2 WS-P3 WS-P4
           END-UNSTRING
           DISPLAY "U [" WS-P1 "][" WS-P2 "][" WS-P3 "][" WS-P4 "]"
           UNSTRING WS-CIUDAD DELIMITED BY WS-SEP
              INTO WS-P1 WS-P2 WS-P3 WS-P5
           DISPLAY "V [" WS-P1 "][" WS-P2 "][" WS-P3 "][" WS-P5 "]"
           IF WS-PTR = 99
              CALL "AUXILIAR" USING WS-NOMBRE BY CONTENT WS-CUENTA
              CALL "OTRO-PROG" USING BY REFERENCE WS-CSV
           END-IF
           DISPLAY "FIN"
           STOP RUN.
