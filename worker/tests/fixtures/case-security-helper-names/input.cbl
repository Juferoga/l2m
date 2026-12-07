       IDENTIFICATION DIVISION.
       PROGRAM-ID. COLL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ROUND-DIV     PIC 9(4) VALUE 5.
       01 FMT-PIC       PIC 9(4) VALUE 6.
       01 FIT-PIC       PIC 9(4) VALUE 6.
       01 FORMAT-SCALED PIC 9(4) VALUE 6.
       01 ROUND-HALF-EVEN PIC 9(4) VALUE 6.
       01 SCALE-FLOAT   PIC 9(4) VALUE 6.
       01 DEC-ADD       PIC 9(4) VALUE 6.
       01 POW10         PIC 9(4) VALUE 6.
       01 BIG           PIC 9(4) VALUE 6.
       01 STRCONV       PIC 9(4) VALUE 6.
       01 STRINGS       PIC 9(4) VALUE 6.
       01 SELF          PIC 9(4) VALUE 6.
       01 LOCALE        PIC 9(4) VALUE 6.
       01 DECIMAL       PIC 9(4) VALUE 6.
       01 ROUND-HALF-EVEN-X PIC 9(4) VALUE 6.
       01 WS-AMT        PIC S9(7)V99 VALUE 10.25.
       01 WS-ED         PIC Z,ZZ9.99.
       01 WS-T          PIC 9(7)V99.
       PROCEDURE DIVISION.
       MAIN-PARA.
           COMPUTE WS-T ROUNDED = WS-AMT / 3.
           DIVIDE WS-AMT BY 7 GIVING WS-T ROUNDED.
           MOVE WS-AMT TO WS-ED.
           COMPUTE ROUND-DIV = ROUND-DIV + FMT-PIC + FIT-PIC + BIG
              + FORMAT-SCALED + SCALE-FLOAT + DEC-ADD + POW10
              + STRCONV + STRINGS + SELF + LOCALE + DECIMAL
              + ROUND-HALF-EVEN.
           DISPLAY WS-ED " " WS-T " " ROUND-DIV.
           PERFORM ROUND-DIV-P.
           PERFORM FMT-PIC-P.
           STOP RUN.
       ROUND-DIV-P.
           DISPLAY "P1".
       FMT-PIC-P.
           DISPLAY "P2".
