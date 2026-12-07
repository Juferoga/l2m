       IDENTIFICATION DIVISION.
       PROGRAM-ID. ARCHIVOS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT ENTRADA ASSIGN TO "movimientos.txt"
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-FS-ENT.
           SELECT SALIDA ASSIGN TO WS-RUTA
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-FS-SAL.
           SELECT NOTAS ASSIGN TO "notas.txt"
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-FS-NOT.
           SELECT FALTANTE ASSIGN TO "no-existe.txt"
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-FS-OTRO.
           SELECT OPTIONAL OPCIONAL ASSIGN TO "tampoco.txt"
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-FS-OTRO.
           SELECT SIN-DIR ASSIGN TO "no-hay-dir/salida.txt"
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS WS-FS-OTRO.
       DATA DIVISION.
       FILE SECTION.
       FD  ENTRADA.
       01  MOV.
           05  MOV-COD          PIC X(4).
           05  MOV-CANT         PIC 9(3).
           05  MOV-MONTO        PIC S9(4)V99.
           05  FILLER           PIC X.
           05  MOV-NOTA         PIC X(8).
       FD  SALIDA.
       01  LIN-SAL.
           05  LS-COD           PIC X(4).
           05  LS-SEP           PIC X(2).
           05  LS-CANT          PIC 9(3).
           05  LS-MONTO         PIC S9(4)V99.
           05  LS-NOTA          PIC X(10).
       FD  NOTAS.
       01  REG-NOTA             PIC X(12).
       FD  FALTANTE.
       01  REG-FALTANTE         PIC X(10).
       FD  OPCIONAL.
       01  REG-OPCIONAL         PIC X(10).
       FD  SIN-DIR.
       01  REG-SIN-DIR          PIC X(10).
       WORKING-STORAGE SECTION.
       01  WS-RUTA              PIC X(30) VALUE "salida.txt".
       01  WS-FS-ENT            PIC XX.
       01  WS-FS-SAL            PIC XX.
       01  WS-FS-NOT            PIC XX.
       01  WS-FS-OTRO           PIC XX.
       01  WS-FIN               PIC X VALUE "N".
           88  FIN-ARCHIVO      VALUE "S".
       01  WS-LEIDOS            PIC 9(3) VALUE 0.
       01  WS-TOTAL-CANT        PIC 9(5) VALUE 0.
       01  WS-TOTAL-MONTO       PIC S9(6)V99 VALUE 0.
       01  WS-LINEA             PIC X(40).
       01  WS-COPIA.
           05  WS-COPIA-COD     PIC X(4).
           05  WS-COPIA-RESTO   PIC X(18).
       01  WS-TITULO            PIC X(20) VALUE "REPORTE DE PRUEBA".
       PROCEDURE DIVISION.
       PRINCIPAL.
           PERFORM ERRORES
           PERFORM LEER-ENTRADA
           PERFORM ESCRIBIR-SALIDA
           PERFORM AGREGAR-SALIDA
           PERFORM MOSTRAR-SALIDA
           PERFORM NOTAS-SIMPLES
           STOP RUN.

       ERRORES.
           OPEN INPUT FALTANTE
           DISPLAY "OPEN INPUT SIN ARCHIVO: " WS-FS-OTRO
           CLOSE FALTANTE
           DISPLAY "CLOSE SIN ABRIR: " WS-FS-OTRO
           OPEN EXTEND FALTANTE
           DISPLAY "OPEN EXTEND SIN ARCHIVO: " WS-FS-OTRO
           OPEN OUTPUT SIN-DIR
           DISPLAY "OPEN OUTPUT SIN CARPETA: " WS-FS-OTRO
           OPEN INPUT OPCIONAL
           DISPLAY "OPEN OPTIONAL: " WS-FS-OTRO
           READ OPCIONAL
               AT END DISPLAY "OPTIONAL VACIO: " WS-FS-OTRO
           END-READ
           CLOSE OPCIONAL.

       LEER-ENTRADA.
           OPEN INPUT ENTRADA
           IF WS-FS-ENT NOT = "00"
               DISPLAY "NO ABRE ENTRADA: " WS-FS-ENT
               STOP RUN
           END-IF
           OPEN INPUT ENTRADA
           DISPLAY "OPEN DOBLE: " WS-FS-ENT
           WRITE MOV
           DISPLAY "WRITE EN INPUT: " WS-FS-ENT
           READ ENTRADA INTO WS-COPIA
           DISPLAY "COPIA: [" WS-COPIA-COD "] [" WS-COPIA-RESTO "]"
           PERFORM MOSTRAR-MOV
           PERFORM UNTIL FIN-ARCHIVO
               READ ENTRADA
                   AT END
                       SET FIN-ARCHIVO TO TRUE
                       DISPLAY "FIN DE ENTRADA: " WS-FS-ENT
                   NOT AT END
                       PERFORM MOSTRAR-MOV
               END-READ
           END-PERFORM
           READ ENTRADA
           DISPLAY "READ TRAS EL FIN: " WS-FS-ENT
           CLOSE ENTRADA
           DISPLAY "LEIDOS: " WS-LEIDOS " CANTIDAD: " WS-TOTAL-CANT
               " MONTO: " WS-TOTAL-MONTO.

       MOSTRAR-MOV.
           ADD 1 TO WS-LEIDOS
           IF MOV-COD = SPACES
               DISPLAY "LINEA VACIA " WS-FS-ENT
           ELSE
               ADD MOV-CANT TO WS-TOTAL-CANT
               ADD MOV-MONTO TO WS-TOTAL-MONTO
               DISPLAY "[" MOV-COD "|" MOV-CANT "|" MOV-MONTO "|"
                   MOV-NOTA "] " WS-FS-ENT
           END-IF.

       ESCRIBIR-SALIDA.
           OPEN OUTPUT SALIDA
           DISPLAY "OPEN OUTPUT: " WS-FS-SAL
           READ SALIDA
           DISPLAY "READ EN OUTPUT: " WS-FS-SAL
           WRITE LIN-SAL FROM WS-TITULO
           MOVE "X001" TO LS-COD
           MOVE " |" TO LS-SEP
           MOVE 7 TO LS-CANT
           MOVE -12.5 TO LS-MONTO
           MOVE "negativo" TO LS-NOTA
           WRITE LIN-SAL AFTER ADVANCING 2 LINES
           MOVE "X002" TO LS-COD
           MOVE 42 TO LS-CANT
           MOVE 300.07 TO LS-MONTO
           MOVE SPACES TO LS-NOTA
           WRITE LIN-SAL BEFORE ADVANCING 2 LINES
           MOVE "X003" TO LS-COD
           MOVE 0 TO LS-CANT
           MOVE -0.01 TO LS-MONTO
           MOVE "fin" TO LS-NOTA
           WRITE LIN-SAL
           DISPLAY "WRITE: " WS-FS-SAL
           CLOSE SALIDA.

       AGREGAR-SALIDA.
           OPEN EXTEND SALIDA
           DISPLAY "OPEN EXTEND: " WS-FS-SAL
           MOVE "X004" TO LS-COD
           MOVE 1 TO LS-CANT
           MOVE 1 TO LS-MONTO
           MOVE "agregado" TO LS-NOTA
           WRITE LIN-SAL AFTER ADVANCING 1 LINE
           CLOSE SALIDA.

       MOSTRAR-SALIDA.
           MOVE "N" TO WS-FIN
           OPEN INPUT SALIDA
           PERFORM UNTIL FIN-ARCHIVO
               READ SALIDA INTO WS-LINEA
                   AT END SET FIN-ARCHIVO TO TRUE
                   NOT AT END
                       PERFORM MOSTRAR-LINEA
               END-READ
           END-PERFORM
           CLOSE SALIDA.

       MOSTRAR-LINEA.
           IF LS-COD(1:1) = "X"
               DISPLAY "{" WS-LINEA "} " LS-CANT " " LS-MONTO
           ELSE
               DISPLAY "{" WS-LINEA "}"
           END-IF.

       NOTAS-SIMPLES.
           OPEN OUTPUT NOTAS
           WRITE REG-NOTA FROM "primera nota larga"
           MOVE "segunda" TO REG-NOTA
           WRITE REG-NOTA
           CLOSE NOTAS
           OPEN INPUT NOTAS
           MOVE "N" TO WS-FIN
           PERFORM UNTIL FIN-ARCHIVO
               READ NOTAS INTO WS-LINEA
                   AT END SET FIN-ARCHIVO TO TRUE
                   NOT AT END DISPLAY "NOTA [" WS-LINEA "] " WS-FS-NOT
               END-READ
           END-PERFORM
           CLOSE NOTAS.
