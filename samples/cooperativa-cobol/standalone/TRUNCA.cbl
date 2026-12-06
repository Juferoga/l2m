       IDENTIFICATION DIVISION.
       PROGRAM-ID. TRUNCA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  A          PIC 9(3) VALUE 999.
       01  B          PIC S9(3) VALUE ZERO.
       01  C          PIC 9(3)V99 VALUE ZERO.
       01  D          PIC S9(3)V99 VALUE ZERO.
       01  N          PIC 9(5) VALUE 12345.
       PROCEDURE DIVISION.
           ADD 1 TO A
           DISPLAY "A " A
           COMPUTE A = 1005
           DISPLAY "A " A
           COMPUTE A = 0 - 7
           DISPLAY "A " A
           COMPUTE B = 0 - 1234
           DISPLAY "B " B
           COMPUTE C = 12345.678
           DISPLAY "C " C
           COMPUTE C ROUNDED = 12345.678
           DISPLAY "C " C
           COMPUTE D ROUNDED = 0 - 99999.995
           DISPLAY "D " D
           MOVE N TO A
           DISPLAY "A " A
           MOVE -5 TO A
           DISPLAY "A " A
           MOVE 7 TO A
           COMPUTE A = 1000 + A
               ON SIZE ERROR DISPLAY "SIZE ERROR " A
               NOT ON SIZE ERROR DISPLAY "OK " A
           END-COMPUTE
           COMPUTE A = 1 + A
               ON SIZE ERROR DISPLAY "SIZE ERROR " A
               NOT ON SIZE ERROR DISPLAY "OK " A
           END-COMPUTE
           ADD 995 TO A
               ON SIZE ERROR DISPLAY "SIZE ERROR " A
           END-ADD
           COMPUTE C ROUNDED = 999.995
               ON SIZE ERROR DISPLAY "SIZE ERROR C " C
           END-COMPUTE
           COMPUTE C = 999.995
               ON SIZE ERROR DISPLAY "SIZE ERROR C " C
               NOT ON SIZE ERROR DISPLAY "OK C " C
           END-COMPUTE
           COMPUTE A = 0 - 5
               ON SIZE ERROR DISPLAY "SIZE ERROR NEG " A
               NOT ON SIZE ERROR DISPLAY "OK NEG " A
           END-COMPUTE
           DIVIDE 0 INTO A
               ON SIZE ERROR DISPLAY "DIV0 " A
           END-DIVIDE
           STOP RUN.
