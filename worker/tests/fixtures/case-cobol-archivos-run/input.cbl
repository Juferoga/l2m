       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARCHRUN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT ENTRADA ASSIGN TO "entrada"
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-FS.
           SELECT SALIDA ASSIGN TO WS-RUTA
               ORGANIZATION IS LINE SEQUENTIAL.
           SELECT FALTA ASSIGN TO "falta.txt"
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD  ENTRADA.
       01  REG-ENT             PIC X(10).
       FD  SALIDA.
       01  REG-SAL.
           05  S-NOM           PIC X(6).
           05  S-NUM           PIC S9(3)V9.
       FD  FALTA.
       01  REG-FALTA           PIC X(5).
       WORKING-STORAGE SECTION.
       01  WS-RUTA             PIC X(20) VALUE "salida.txt".
       01  WS-FS               PIC XX.
       01  WS-N                PIC 99 VALUE 0.
       PROCEDURE DIVISION.
           OPEN INPUT ENTRADA OUTPUT SALIDA
           DISPLAY "ESTADO " WS-FS
           PERFORM UNTIL WS-FS = "10"
               READ ENTRADA
                   NOT AT END
                       ADD 1 TO WS-N
                       MOVE REG-ENT TO S-NOM
                       COMPUTE S-NUM = WS-N * -1.5
                       WRITE REG-SAL
                       DISPLAY "LEIDO [" REG-ENT "] " WS-FS
               END-READ
           END-PERFORM
           DISPLAY "FIN " WS-FS " " WS-N
           CLOSE ENTRADA SALIDA
           OPEN INPUT FALTA
           DISPLAY "NO LLEGA"
           STOP RUN.
