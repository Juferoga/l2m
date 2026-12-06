       IDENTIFICATION DIVISION.
       PROGRAM-ID. DESAFIO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  AMOUNT              PIC 9(5) VALUE 250.
       PROCEDURE DIVISION.
           IF AMOUNT > 0
              DISPLAY "VALID"
           ELSE
              DISPLAY "INVALID"
           END-IF
           STOP RUN.
