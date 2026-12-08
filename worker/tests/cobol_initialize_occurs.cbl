>>SOURCE FORMAT FREE
identification division.
program-id. INIT-OCCURS.
data division.
working-storage section.
01 ws-tabla.
   05 ws-fila occurs 3 times.
      10 ws-cod pic x(3) value "ABC".
      10 filler pic x value "-".
      10 ws-cant pic 9(3) value 7.
      10 ws-precio pic s9(3)v99 value -1.25.
01 ws-resumen.
   05 ws-titulo pic x(4) value "TOTL".
   05 ws-detalle.
      10 ws-nivel occurs 2 times.
         15 ws-letra pic x value "Z".
         15 ws-num pic 9(2) value 9.
   05 ws-extra pic 9(2) value 5.
01 ws-lista.
   05 ws-item pic 9(3) occurs 4 times value 1.
01 ws-i pic 9 value 0.
procedure division.
    display "ANTES"
    perform mostrar
    initialize ws-fila(2)
    display "FILA(2)"
    perform mostrar
    move 3 to ws-i
    initialize ws-fila(ws-i)
    display "FILA(I=3)"
    perform mostrar
    initialize ws-nivel(1)
    display "NIVEL(1)"
    perform mostrar
    initialize ws-item(2)
    display "ITEM(2)"
    perform mostrar
    initialize ws-tabla ws-resumen ws-lista
    display "TODO"
    perform mostrar
    move "QQQ" to ws-cod(1)
    move 1 to ws-cant(1)
    move 8 to ws-precio(1)
    initialize ws-fila(ws-cant(1))
    display "AUTO"
    perform mostrar
    stop run.
mostrar.
    perform varying ws-i from 1 by 1 until ws-i > 3
        display ws-i " " ws-cod(ws-i) "|" ws-cant(ws-i) "|" ws-precio(ws-i)
    end-perform
    display ws-titulo "|" ws-extra
    perform varying ws-i from 1 by 1 until ws-i > 2
        display ws-i " " ws-letra(ws-i) "|" ws-num(ws-i)
    end-perform
    perform varying ws-i from 1 by 1 until ws-i > 4
        display ws-i " " ws-item(ws-i)
    end-perform.
