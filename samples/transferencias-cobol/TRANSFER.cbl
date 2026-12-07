       IDENTIFICATION DIVISION.
       PROGRAM-ID. TRANSFER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY CUENTA REPLACING ==:P:== BY ==ORI== ==:N:== BY ==20==.
       COPY CUENTA REPLACING ==:P:== BY ==DES== ==:N:== BY ==12==.
       COPY MOVTO.
       01  WS-SALDO-ED             PIC Z,ZZZ,ZZ9.99.
       PROCEDURE DIVISION.
       0000-PRINCIPAL.
           DISPLAY "TRANSFERENCIAS FICTICIAS"
           MOVE 1001 TO ORI-ID
           MOVE "ANA FICTICIA" TO ORI-TITULAR
           MOVE 850000.00 TO ORI-SALDO
           MOVE 2002 TO DES-ID
           MOVE "LUIS EJEMPLO" TO DES-TITULAR
           MOVE 125000.50 TO DES-SALDO
           DISPLAY "[" ORI-TITULAR "] [" DES-TITULAR "]"
           COPY MOSTRAR REPLACING ==ETIQUETA== BY =="ORIGEN "==
                                  ==CUENTA-ID== BY ==ORI-ID==
                                  ==CAMPO== BY ==ORI-SALDO==.
           COPY MOSTRAR REPLACING ==ETIQUETA== BY =="DESTINO"==
                                  ==CUENTA-ID== BY ==DES-ID==
                                  ==CAMPO== BY ==DES-SALDO==.
           MOVE 300000.00 TO MOV-MONTO
           CALL "APLICAR" USING MOVIMIENTO
           IF MOV-ESTADO = "APROBADO"
               SUBTRACT MOV-MONTO MOV-COMISION FROM ORI-SALDO
               ADD MOV-MONTO TO DES-SALDO
           END-IF
           DISPLAY "ESTADO " MOV-ESTADO
           COPY MOSTRAR REPLACING ==ETIQUETA== BY =="ORIGEN "==
                                  ==CUENTA-ID== BY ==ORI-ID==
                                  ==CAMPO== BY ==ORI-SALDO==.
           COPY MOSTRAR REPLACING ==ETIQUETA== BY =="DESTINO"==
                                  ==CUENTA-ID== BY ==DES-ID==
                                  ==CAMPO== BY ==DES-SALDO==.
           STOP RUN.
