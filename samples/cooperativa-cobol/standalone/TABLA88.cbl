       IDENTIFICATION DIVISION.
       PROGRAM-ID. TABLA88.
      * Pedidos en una tabla OCCURS con niveles 88 por elemento.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-TOTAL-PEDIDOS    PIC 9(2) VALUE 6.
       01  WS-I                PIC 9(2) VALUE ZERO.
       01  WS-TABLA-PEDIDOS.
           05  WS-PEDIDO OCCURS 6 TIMES.
               10  WS-CODIGO       PIC X(4).
               10  WS-CANAL        PIC X.
                   88  CANAL-WEB       VALUE "W".
                   88  CANAL-TIENDA    VALUE "T" "K".
               10  WS-PRIORIDAD    PIC 9.
                   88  PRIORIDAD-ALTA  VALUE 1 THRU 3.
               10  WS-CANTIDAD     PIC 9(3).
               10  WS-PRECIO       PIC 9(5)V99.
               10  WS-IMPORTE      PIC 9(6)V99.
               10  WS-ESTADO       PIC X.
                   88  PEDIDO-PENDIENTE VALUE "P".
                   88  PEDIDO-OK        VALUE "S".
                   88  PEDIDO-MALO      VALUE "N".
       01  WS-ACEPTADOS        PIC 9(3) VALUE ZERO.
       01  WS-RECHAZADOS       PIC 9(3) VALUE ZERO.
       01  WS-URGENTES         PIC 9(3) VALUE ZERO.
       01  WS-UNIDADES-WEB     PIC 9(5) VALUE ZERO.
       01  WS-UNIDADES-TIENDA  PIC 9(5) VALUE ZERO.
       01  WS-TOTAL            PIC 9(8)V99 VALUE ZERO.
       01  WS-RECARGO          PIC 9(6)V99 VALUE ZERO.
       01  WS-MOTIVO           PIC X(20) VALUE SPACES.
       PROCEDURE DIVISION.
       PRINCIPAL.
           PERFORM CARGAR
           PERFORM VARYING WS-I FROM 1 BY 1
                   UNTIL WS-I > WS-TOTAL-PEDIDOS
               PERFORM PROCESAR
           END-PERFORM
           PERFORM RESUMEN
           STOP RUN.

       CARGAR.
           MOVE "P001" TO WS-CODIGO(1)
           MOVE "W" TO WS-CANAL(1)
           MOVE 2 TO WS-PRIORIDAD(1)
           MOVE 3 TO WS-CANTIDAD(1)
           MOVE 1250.50 TO WS-PRECIO(1)
           MOVE "P002" TO WS-CODIGO(2)
           MOVE "T" TO WS-CANAL(2)
           MOVE 5 TO WS-PRIORIDAD(2)
           MOVE 10 TO WS-CANTIDAD(2)
           MOVE 200.00 TO WS-PRECIO(2)
           MOVE "P003" TO WS-CODIGO(3)
           MOVE "K" TO WS-CANAL(3)
           MOVE 1 TO WS-PRIORIDAD(3)
           MOVE 4 TO WS-CANTIDAD(3)
           MOVE 99.50 TO WS-PRECIO(3)
           MOVE "P004" TO WS-CODIGO(4)
           MOVE "W" TO WS-CANAL(4)
           MOVE 4 TO WS-PRIORIDAD(4)
           MOVE 0 TO WS-CANTIDAD(4)
           MOVE 80.00 TO WS-PRECIO(4)
           MOVE "P005" TO WS-CODIGO(5)
           MOVE "X" TO WS-CANAL(5)
           MOVE 2 TO WS-PRIORIDAD(5)
           MOVE 2 TO WS-CANTIDAD(5)
           MOVE 10.00 TO WS-PRECIO(5)
           MOVE "P006" TO WS-CODIGO(6)
           MOVE "W" TO WS-CANAL(6)
           MOVE 9 TO WS-PRIORIDAD(6)
           MOVE 500 TO WS-CANTIDAD(6)
           MOVE 9999.99 TO WS-PRECIO(6)
           PERFORM VARYING WS-I FROM 1 BY 1
                   UNTIL WS-I > WS-TOTAL-PEDIDOS
               SET PEDIDO-PENDIENTE(WS-I) TO TRUE
               MOVE ZERO TO WS-IMPORTE(WS-I)
           END-PERFORM.

       PROCESAR.
           IF WS-CANTIDAD(WS-I) = ZERO
               MOVE "SIN CANTIDAD" TO WS-MOTIVO
               PERFORM RECHAZAR
               EXIT PARAGRAPH
           END-IF
           IF NOT (CANAL-WEB(WS-I) OR CANAL-TIENDA(WS-I))
               MOVE "CANAL INVALIDO" TO WS-MOTIVO
               PERFORM RECHAZAR
               EXIT PARAGRAPH
           END-IF
           COMPUTE WS-IMPORTE(WS-I) =
               WS-CANTIDAD(WS-I) * WS-PRECIO(WS-I)
               ON SIZE ERROR
                   MOVE "DESBORDE" TO WS-MOTIVO
                   PERFORM RECHAZAR
                   EXIT PARAGRAPH
           END-COMPUTE
           EVALUATE TRUE
               WHEN CANAL-WEB(WS-I)
                   ADD WS-CANTIDAD(WS-I) TO WS-UNIDADES-WEB
               WHEN CANAL-TIENDA(WS-I)
                   ADD WS-CANTIDAD(WS-I) TO WS-UNIDADES-TIENDA
               WHEN OTHER
                   DISPLAY "CANAL SIN CLASIFICAR"
           END-EVALUATE
           IF PRIORIDAD-ALTA(WS-I)
               ADD 1 TO WS-URGENTES
               COMPUTE WS-RECARGO =
                   WS-RECARGO + WS-IMPORTE(WS-I) * 2 / 100
           END-IF
           ADD WS-IMPORTE(WS-I) TO WS-TOTAL
           SET PEDIDO-OK(WS-I) TO TRUE
           ADD 1 TO WS-ACEPTADOS
           DISPLAY "PEDIDO " WS-CODIGO(WS-I)
               " IMPORTE " WS-IMPORTE(WS-I).

       RECHAZAR.
           SET PEDIDO-MALO(WS-I) TO TRUE
           ADD 1 TO WS-RECHAZADOS
           DISPLAY "RECHAZADO " WS-CODIGO(WS-I)
               " " FUNCTION TRIM(WS-MOTIVO).

       RESUMEN.
           PERFORM VARYING WS-I FROM 1 BY 1
                   UNTIL WS-I > WS-TOTAL-PEDIDOS
               EVALUATE TRUE
                   WHEN PEDIDO-OK(WS-I)
                       DISPLAY WS-CODIGO(WS-I) " OK"
                   WHEN PEDIDO-MALO(WS-I)
                       DISPLAY WS-CODIGO(WS-I) " RECHAZADO"
                   WHEN OTHER
                       DISPLAY WS-CODIGO(WS-I) " PENDIENTE"
               END-EVALUATE
           END-PERFORM
           DISPLAY "ACEPTADOS: " WS-ACEPTADOS
           DISPLAY "RECHAZADOS: " WS-RECHAZADOS
           DISPLAY "URGENTES: " WS-URGENTES
           DISPLAY "UNIDADES WEB: " WS-UNIDADES-WEB
           DISPLAY "UNIDADES TIENDA: " WS-UNIDADES-TIENDA
           DISPLAY "TOTAL: " WS-TOTAL
           DISPLAY "RECARGO: " WS-RECARGO.
