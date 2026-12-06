       IDENTIFICATION DIVISION.
       PROGRAM-ID. CUENTAS-SQL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01  WS-ID          PIC 9(6) VALUE 1001.
       01  WS-NOMBRE      PIC X(12) VALUE SPACES.
       01  WS-SALDO       PIC S9(7)V99 VALUE ZERO.
       01  WS-NOTA        PIC X(24) VALUE "it's */ ${x} \u000a ""q""".
       01  WS-IND         PIC S9(4) COMP VALUE 0.
       01  WS-FILAS       PIC 9(3) VALUE 0.
           EXEC SQL END DECLARE SECTION END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR
               SELECT ID, SALDO FROM CUENTAS
                WHERE SALDO > :WS-SALDO
                ORDER BY ID
           END-EXEC.
       PROCEDURE DIVISION.
           EXEC SQL
               SELECT NOMBRE, SALDO
                 INTO :WS-NOMBRE, :WS-SALDO:WS-IND
                 FROM CUENTAS
                WHERE ID = :WS-ID
           END-EXEC
           DISPLAY "SELECT " SQLCODE " " WS-NOMBRE "|" WS-SALDO
               " " WS-IND
           EXEC SQL
               SELECT NOTA INTO :WS-NOTA:WS-IND
                 FROM CUENTAS WHERE ID = :WS-ID
           END-EXEC
           DISPLAY "NOTA " SQLCODE " " WS-IND " " WS-NOTA
           ADD 100.25 TO WS-SALDO
           EXEC SQL
               UPDATE CUENTAS
                  SET SALDO = :WS-SALDO, NOTA = :WS-NOTA
                WHERE ID = :WS-ID
                  AND NOMBRE <> 'O''Brien */ ${y} \u000a "z"'
           END-EXEC
           DISPLAY "UPDATE " SQLCODE
           EXEC SQL
               INSERT INTO MOVIMIENTOS (CUENTA, MONTO, NOTA)
               VALUES (:WS-ID, :WS-SALDO, 'abono')
           END-EXEC
           DISPLAY "INSERT " SQLCODE
           EXEC SQL
               DELETE FROM PENDIENTES WHERE CUENTA = :WS-ID
           END-EXEC
           DISPLAY "DELETE " SQLCODE
           MOVE 9999 TO WS-ID
           EXEC SQL
               SELECT NOMBRE INTO :WS-NOMBRE
                 FROM CUENTAS WHERE ID = :WS-ID
           END-EXEC
           IF SQLCODE = 100
               DISPLAY "NO ENCONTRADO " WS-ID " " WS-NOMBRE
           END-IF
           EXEC SQL OPEN C1 END-EXEC
           PERFORM UNTIL SQLCODE NOT = 0
               EXEC SQL FETCH C1 INTO :WS-ID, :WS-SALDO END-EXEC
               IF SQLCODE = 0
                   ADD 1 TO WS-FILAS
                   DISPLAY "FILA " WS-ID " " WS-SALDO
               END-IF
           END-PERFORM
           DISPLAY "FIN CURSOR " SQLCODE
           EXEC SQL CLOSE C1 END-EXEC
           EXEC SQL COMMIT WORK END-EXEC
           DISPLAY "FILAS " WS-FILAS " " SQLCODE
           STOP RUN.
