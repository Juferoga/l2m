       IDENTIFICATION DIVISION.
       PROGRAM-ID. HOSTIL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-A PIC X(30) VALUE "a\\u000a`${x}{}%s'‮⁦z".
       01  WS-N PIC 9(3) VALUE 5.
       PROCEDURE DIVISION.
           DISPLAY "HOLA {} " WS-N
           DISPLAY "q\\u000a`${x}{y}%s' " WS-N " " WS-A
           DISPLAY "fin\" WS-N
           EXEC SQL SELECT "\u000aSystem.out.println("PWNED");//" END-EXEC
           EXEC SQL SELECT "*/ ‮ \u000d PWNED" END-EXEC
           GOBACK.
