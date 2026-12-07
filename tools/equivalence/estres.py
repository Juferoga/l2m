import random
import sys

SEED = 2027
AMOUNTS = 12
RATES = 6


def amount(rng):
    digits = rng.choice([3, 6, 9, 12, 15, 15])
    whole = rng.randrange(10 ** (digits - 1), 10**digits)
    cents = rng.randrange(100)
    sign = "-" if rng.random() < 0.3 else ""
    return f"{sign}{whole}.{cents:02d}"


def rate(rng):
    return f"{rng.randrange(10)}.{rng.randrange(1, 10**6):06d}"


def data(rng):
    lines = []
    for index in range(1, AMOUNTS + 1):
        lines.append(f"       01  M{index:02d}  PIC S9(15)V99 VALUE {amount(rng)}.")
    for index in range(1, RATES + 1):
        lines.append(f"       01  T{index:02d}  PIC 9V9(6) VALUE {rate(rng)}.")
    lines += [
        "       01  R2   PIC S9(15)V99 VALUE ZERO.",
        "       01  R4   PIC S9(13)V9(4) VALUE ZERO.",
        "       01  RU   PIC 9(15)V99 VALUE ZERO.",
        "       01  RS   PIC S9(5)V99 VALUE ZERO.",
        "       01  RC   PIC 9(3)V99 VALUE ZERO.",
        "       01  RI   PIC S9(7) VALUE ZERO.",
        "       01  RK   PIC 9(3) VALUE ZERO.",
    ]
    return lines


TARGETS = ["R2", "R4", "RU", "RS", "RC", "RI", "RK"]


def operand(rng):
    if rng.random() < 0.75:
        return f"M{rng.randrange(1, AMOUNTS + 1):02d}"
    return str(rng.choice([3, 7, 12, 360, 1000, 25]))


def factor(rng):
    if rng.random() < 0.7:
        return f"T{rng.randrange(1, RATES + 1):02d}"
    return rng.choice(["1.5", "0.9", "1.07", "12", "0.035"])


def divisor(rng):
    return rng.choice(["3", "7", "11", "12", "360", "1.5", "0.9", f"T{rng.randrange(1, RATES + 1):02d}"])


def expression(rng):
    kind = rng.randrange(8)
    a, b = operand(rng), operand(rng)
    if kind == 0:
        return f"{a} * {factor(rng)}"
    if kind == 1:
        return f"{a} / {divisor(rng)} / {divisor(rng)}"
    if kind == 2:
        return f"{a} - {b}"
    if kind == 3:
        return f"{a} * {factor(rng)} + {b}"
    if kind == 4:
        return f"({a} + {b}) / {divisor(rng)} * {factor(rng)}"
    if kind == 5:
        return f"{a} / {divisor(rng)} * 3"
    if kind == 6:
        return f"{a} * {factor(rng)} * {factor(rng)}"
    return f"0 - {a} / {divisor(rng)}"


def statements(rng, count):
    lines = []
    for number in range(1, count + 1):
        target = rng.choice(TARGETS)
        rounded = " ROUNDED" if rng.random() < 0.5 else ""
        expr = expression(rng)
        label = f"L{number:03d}"
        guarded = rng.random() < 0.15
        lines.append(f"           COMPUTE {target}{rounded} =")
        lines.append(f"               {expr}")
        if guarded:
            lines.append(f"               ON SIZE ERROR DISPLAY \"{label} SE \" {target}")
            lines.append(f"               NOT ON SIZE ERROR DISPLAY \"{label} OK \" {target}")
            lines.append("           END-COMPUTE")
        else:
            lines.append(f"           DISPLAY \"{label} \" {target}")
    return lines


def verbs(rng, start, count):
    lines = []
    for number in range(start, start + count):
        a, b = f"M{rng.randrange(1, AMOUNTS + 1):02d}", f"M{rng.randrange(1, AMOUNTS + 1):02d}"
        target = rng.choice(TARGETS)
        rounded = " ROUNDED" if rng.random() < 0.5 else ""
        verb = rng.randrange(4)
        if verb == 0:
            lines.append(f"           ADD {a} {b} GIVING {target}{rounded}")
        elif verb == 1:
            lines.append(f"           SUBTRACT {a} FROM {b} GIVING {target}{rounded}")
        elif verb == 2:
            lines.append(f"           MULTIPLY {a} BY {factor(rng)} GIVING {target}{rounded}")
        else:
            lines.append(f"           DIVIDE {a} BY {divisor(rng)} GIVING {target}{rounded}")
        lines.append(f"           DISPLAY \"L{number:03d} \" {target}")
    return lines


def program(count=240, verb_count=60):
    rng = random.Random(SEED)
    lines = [
        "       IDENTIFICATION DIVISION.",
        "       PROGRAM-ID. ESTRES.",
        "       DATA DIVISION.",
        "       WORKING-STORAGE SECTION.",
    ]
    lines += data(rng)
    lines.append("       PROCEDURE DIVISION.")
    lines += statements(rng, count)
    lines += verbs(rng, count + 1, verb_count)
    lines.append("           STOP RUN.")
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    sys.stdout.write(program())
