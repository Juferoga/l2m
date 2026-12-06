       IDENTIFICATION DIVISION.
       PROGRAM-ID. VERBOS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-A            PIC S9(5) VALUE 10.
       01  WS-B            PIC 9(5) VALUE 3.
       01  WS-Q            PIC 9(5).
       01  WS-R            PIC 9(5).
       01  WS-AVG          PIC 9(5)V99.
       01  WS-NAME         PIC X(20) VALUE SPACES.
       01  WS-FLAG         PIC X VALUE "N".
           88  WS-YES      VALUE "Y".
           88  WS-NO       VALUE "N".
       01  WS-TABLE.
           05  WS-ITEM     PIC 9(3) OCCURS 5 TIMES.
       01  WS-I            PIC 99.
       01  WS-COUNT        PIC 9(3) VALUE 0.
       01  WS-CODE         PIC X(2) VALUE "B1".
       PROCEDURE DIVISION.
       MAIN-PARA.
           DIVIDE WS-A BY WS-B GIVING WS-Q REMAINDER WS-R
           DIVIDE WS-B INTO WS-A GIVING WS-AVG ROUNDED
           MULTIPLY 2 BY WS-A
           ADD 1 2 TO WS-COUNT
           SUBTRACT 1 FROM WS-COUNT
           COMPUTE WS-AVG = (WS-A + WS-B) / 2
           MOVE "ANA" TO WS-NAME
           SET WS-YES TO TRUE
           IF WS-YES AND WS-A > 5 OR WS-B = 3
               DISPLAY "SI " WS-NAME
           END-IF
           IF WS-A NOT = 0 AND NOT WS-NO
               DISPLAY "A=" WS-A
           END-IF
           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 5
               MOVE WS-I TO WS-ITEM (WS-I)
               ADD WS-ITEM (WS-I) TO WS-COUNT
           END-PERFORM
           PERFORM 3 TIMES
               DISPLAY "VUELTA"
           END-PERFORM
           PERFORM UNTIL WS-COUNT < 10
               SUBTRACT 10 FROM WS-COUNT
           END-PERFORM
           EVALUATE TRUE
               WHEN WS-A > 100
                   DISPLAY "GRANDE"
               WHEN WS-A > 10 AND WS-B < 5
                   DISPLAY "MEDIO"
               WHEN OTHER
                   DISPLAY "PEQUENO"
           END-EVALUATE
           EVALUATE WS-CODE
               WHEN "A1"
               WHEN "B1"
                   DISPLAY "CODIGO AB"
               WHEN OTHER
                   CONTINUE
           END-EVALUATE
           IF WS-NAME IS NUMERIC
               DISPLAY "NUMERICO"
           END-IF
           INITIALIZE WS-NAME WS-COUNT
           PERFORM SUB-PARA THRU SUB-EXIT
           DISPLAY "FIN " WS-COUNT
           GOBACK.
       SUB-PARA.
           IF WS-COUNT > 0
               GO TO SUB-EXIT
           END-IF
           DISPLAY "SUB".
       SUB-EXIT.
           EXIT.
