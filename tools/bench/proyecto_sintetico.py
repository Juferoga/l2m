import pathlib
import sys


def program(index, blocks, books):
    name = f"PROG{index:03d}"
    lines = [
        "       IDENTIFICATION DIVISION.",
        f"       PROGRAM-ID. {name}.",
        "       DATA DIVISION.",
        "       WORKING-STORAGE SECTION.",
    ]
    for book in range(books):
        lines.append(f"       COPY LIBRO{(index + book) % 10:02d}.")
    lines += [
        "       01  WS-A            PIC S9(7) VALUE 10.",
        "       01  WS-B            PIC 9(5) VALUE 3.",
        "       01  WS-Q            PIC 9(7).",
        "       01  WS-R            PIC 9(5).",
        "       01  WS-AVG          PIC 9(5)V99.",
        "       01  WS-NAME         PIC X(20) VALUE SPACES.",
        "       01  WS-FLAG         PIC X VALUE \"N\".",
        "           88  WS-YES      VALUE \"Y\".",
        "       01  WS-TABLE.",
        "           05  WS-ITEM     PIC 9(3) OCCURS 5 TIMES.",
        "       01  WS-I            PIC 99.",
        "       01  WS-COUNT        PIC 9(5) VALUE 0.",
        "       LINKAGE SECTION.",
        "       01  LK-TOTAL        PIC 9(7).",
        "       PROCEDURE DIVISION USING LK-TOTAL.",
        "       MAIN-PARA.",
    ]
    for block in range(blocks):
        lines += [
            f"           COMPUTE WS-AVG = (WS-A + WS-B + {block}) / 2",
            f"           IF WS-A > {block} AND WS-B < {block + 7}",
            f"               ADD {block} TO WS-COUNT",
            f"               MOVE \"BLOQUE {block}\" TO WS-NAME",
            "           ELSE",
            "               SUBTRACT 1 FROM WS-COUNT",
            "           END-IF",
            "           PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 5",
            "               MOVE WS-I TO WS-ITEM (WS-I)",
            "               ADD WS-ITEM (WS-I) TO WS-COUNT",
            "           END-PERFORM",
            "           EVALUATE TRUE",
            f"               WHEN WS-COUNT > {block * 3}",
            f"                   DISPLAY \"ALTO {block} \" WS-COUNT",
            "               WHEN OTHER",
            "                   CONTINUE",
            "           END-EVALUATE",
            f"           DIVIDE WS-A BY WS-B GIVING WS-Q REMAINDER WS-R",
        ]
    lines += [
        "           ADD WS-COUNT TO LK-TOTAL",
        "           GOBACK.",
    ]
    return name, "\n".join(lines) + "\n"


def copybook(index):
    return "\n".join([
        f"       01  LIB{index:02d}-REG.",
        f"           05  LIB{index:02d}-ID       PIC 9(6).",
        f"           05  LIB{index:02d}-NOMBRE   PIC X(30).",
        f"           05  LIB{index:02d}-SALDO    PIC S9(9)V99.",
    ]) + "\n"


def main():
    out = pathlib.Path(sys.argv[1])
    programs = int(sys.argv[2]) if len(sys.argv) > 2 else 80
    blocks = int(sys.argv[3]) if len(sys.argv) > 3 else 35
    books = 2
    (out / "copy").mkdir(parents=True, exist_ok=True)
    for index in range(10):
        (out / "copy" / f"LIBRO{index:02d}.cpy").write_text(copybook(index))
    names = []
    for index in range(programs):
        name, text = program(index, blocks, books)
        names.append(name)
        (out / f"{name}.cbl").write_text(text)
    main_lines = [
        "       IDENTIFICATION DIVISION.",
        "       PROGRAM-ID. PRINCIPAL.",
        "       DATA DIVISION.",
        "       WORKING-STORAGE SECTION.",
        "       01  WS-TOTAL        PIC 9(7) VALUE 0.",
        "       PROCEDURE DIVISION.",
    ]
    for name in names:
        main_lines.append(f"           CALL \"{name}\" USING WS-TOTAL")
    main_lines += ["           DISPLAY \"TOTAL \" WS-TOTAL", "           STOP RUN."]
    (out / "PRINCIPAL.cbl").write_text("\n".join(main_lines) + "\n")


if __name__ == "__main__":
    main()
