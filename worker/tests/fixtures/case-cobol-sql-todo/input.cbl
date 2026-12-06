       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQL-TODO.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  WS-ID   PIC 9(6) VALUE 1.
       01  WS-SQL  PIC X(80) VALUE SPACES.
       PROCEDURE DIVISION.
           EXEC SQL WHENEVER SQLERROR GO TO FALLO END-EXEC
           EXEC SQL
               PREPARE S1 FROM :WS-SQL
           END-EXEC
           EXEC SQL
               SELECT A.ID, '*/ ${x} \u000a   fin'
                 FROM CUENTAS A
                WHERE A.ID = 1
                  AND A.NOTA = 'sin INTO: queda como TODO'
           END-EXEC
           EXEC SQL
               SELECT
                   COLUMNA_01,
                   COLUMNA_02,
                   COLUMNA_03,
                   COLUMNA_04,
                   COLUMNA_05,
                   COLUMNA_06,
                   COLUMNA_07,
                   COLUMNA_08,
                   COLUMNA_09,
                   COLUMNA_10,
                   COLUMNA_11,
                   COLUMNA_12,
                   COLUMNA_13,
                   COLUMNA_14,
                   COLUMNA_15,
                   COLUMNA_16,
                   COLUMNA_17,
                   COLUMNA_18,
                   COLUMNA_19,
                   COLUMNA_20,
                   COLUMNA_21,
                   COLUMNA_22,
                   COLUMNA_23,
                   COLUMNA_24,
                   COLUMNA_25,
                   COLUMNA_26,
                   COLUMNA_27,
                   COLUMNA_28,
                   COLUMNA_29,
                   COLUMNA_30,
                   COLUMNA_31,
                   COLUMNA_32,
                   COLUMNA_33,
                   COLUMNA_34,
                   COLUMNA_35,
                   COLUMNA_36,
                   COLUMNA_37,
                   COLUMNA_38,
                   COLUMNA_39,
                   COLUMNA_40,
                   COLUMNA_41,
                   COLUMNA_42,
                   COLUMNA_43,
                   COLUMNA_44,
                   COLUMNA_45,
                   COLUMNA_46,
                   COLUMNA_47,
                   COLUMNA_48,
                   COLUMNA_49,
                   COLUMNA_50,
                   ULTIMA
                 INTO :WS-NO-DECLARADA
                 FROM TABLA_ANCHA
           END-EXEC
           DISPLAY WS-ID
           STOP RUN.
