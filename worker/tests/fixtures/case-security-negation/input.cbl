       IDENTIFICATION DIVISION.
       PROGRAM-ID. NEG.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 WS-A PIC S9(4) VALUE 0.
       01 WS-B PIC S9(4) VALUE 10.
       01 WS-C COMP-2.
       01 WS-D COMP-2 VALUE 3.
       PROCEDURE DIVISION.
       MAIN-PARA.
           COMPUTE WS-A = - (- WS-B).
           COMPUTE WS-A = - - WS-B.
           COMPUTE WS-C = - (- WS-D).
           DISPLAY WS-A " " WS-B.
           IF WS-C = WS-D
               DISPLAY "C OK"
           END-IF.
           STOP RUN.
