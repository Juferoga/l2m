import argparse
import collections
import concurrent.futures
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time

ENGINE = os.environ.get("L2M_ENGINE", "migrador-worker")
MAX_BYTES = 64 * 1024
MAX_LINES = 5000

COBOL_CONSTRUCTS = [
    ("EXEC CICS", r"\bEXEC\s+CICS\b"),
    ("EXEC SQL", r"\bEXEC\s+SQL\b"),
    ("EXEC DLI y otros EXEC", r"(?<![\w-])EXEC\s+(?!CICS\b|SQL\b)[A-Z]+"),
    ("COPY REPLACING", r"\bCOPY\s+[\w\-\"'.]+\s+(?:(?:OF|IN)\s+[\w\-\"']+\s+)?(?:SUPPRESS\s+)?REPLACING\b"),
    ("REPLACE", r"\bREPLACE\s+(==|OFF\b|LEADING\b|TRAILING\b)"),
    ("COPY", r"\bCOPY\s+[\w\-\"']"),
    ("XML/JSON GENERATE/PARSE", r"\b(XML|JSON)\s+(GENERATE|PARSE)\b"),
    ("COBOL orientado a objetos", r"\b(CLASS-ID|METHOD-ID|INVOKE|FACTORY)\b"),
    ("programas anidados (END PROGRAM)", r"\bEND\s+PROGRAM\b"),
    ("Report Writer", r"\bREPORT\s+SECTION\b|(?<![\w-])(INITIATE|GENERATE|TERMINATE)\s+[A-Z]"),
    ("COMMUNICATION SECTION", r"\bCOMMUNICATION\s+SECTION\b|(?<![\w-])(ENABLE|DISABLE|PURGE)\s+(INPUT|OUTPUT|I-O|[A-Z])"),
    ("SCREEN SECTION", r"\bSCREEN\s+SECTION\b"),
    ("DECLARATIVES", r"\bDECLARATIVES\b"),
    ("GO TO DEPENDING ON", r"\bGO\s+(TO\s+)?[\w\- ]+\bDEPENDING\b"),
    ("ALTER", r"(?<![\w-])ALTER\s+[A-Z]"),
    ("literales X\"..\" / Z\"..\" / N\"..\"", r"(?<![\w-])(X|Z|N|NX|G|B)\"\""),
    ("SET ... TO ENTRY (procedure-pointer)", r"\bTO\s+ENTRY\b"),
    ("ENTRY", r"(?<![\w-])ENTRY\s+[\"']"),
    ("PERFORM UNTIL EXIT", r"\bUNTIL\s+EXIT\b"),
    ("nombres de usuario que empiezan con END-", r"(?<![\w-])END-(?!(?:IF|PERFORM|EVALUATE|READ|WRITE|REWRITE|DELETE|START|RETURN|SEARCH|STRING|UNSTRING|CALL|COMPUTE|ADD|SUBTRACT|MULTIPLY|DIVIDE|EXEC|ACCEPT|DISPLAY|INVOKE|RECEIVE|JSON|XML|MULTIPLY|SUBTRACT)(?![\w-]))[A-Z0-9][\w-]*"),
    ("OCCURS DEPENDING ON", r"\bOCCURS\b[^.]*?\bDEPENDING\b"),
    ("SORT/MERGE/RELEASE/RETURN", r"(?<![\w-])(SORT|MERGE)\s+[A-Z][\w-]*\s+(ON\s+)?(ASCENDING|DESCENDING)\b|(?<![\w-])RELEASE\s+[A-Z]|(?<![\w-])RETURN\s+[A-Z][\w-]*\s+(RECORD|INTO|AT|END)"),
    ("SELECT ... ASSIGN / FD", r"\bSELECT\s+(OPTIONAL\s+)?[\w-]+\s+ASSIGN\b|(?<![\w-])[FS]D\s+[A-Z]"),
    ("OPEN/CLOSE de archivos", r"(?<![\w-])OPEN\s+(INPUT|OUTPUT|I-O|EXTEND)\b|(?<![\w-])CLOSE\s+[A-Z]"),
    ("READ/WRITE/REWRITE/DELETE/START", r"(?<![\w-])(READ|WRITE|REWRITE|START)\s+[A-Z][\w-]*|(?<![\w-])DELETE\s+[A-Z][\w-]*\s+(RECORD|INVALID)"),
    ("INVALID KEY / AT END", r"\bINVALID\s+KEY\b|\bAT\s+END\b"),
    ("SEARCH ALL", r"\bSEARCH\s+ALL\b"),
    ("SEARCH", r"(?<![\w-])SEARCH\s+(?!ALL\b)[A-Z]"),
    ("INSPECT", r"(?<![\w-])INSPECT\s+[A-Z]"),
    ("UNSTRING", r"(?<![\w-])UNSTRING\s+[A-Z\"']"),
    ("STRING", r"(?<![\w-])STRING\s+[A-Z\"'(]"),
    ("REDEFINES", r"\bREDEFINES\b"),
    ("RENAMES (nivel 66)", r"\bRENAMES\b"),
    ("OCCURS", r"\bOCCURS\b"),
    ("INDEXED BY", r"\bINDEXED\s+BY\b"),
    ("COMP-3 / PACKED-DECIMAL", r"\b(COMP|COMPUTATIONAL)-3\b|\bPACKED-DECIMAL\b"),
    ("COMP-1 / COMP-2", r"\b(COMP|COMPUTATIONAL)-[12]\b"),
    ("COMP / BINARY / COMP-5", r"\b(COMP|COMPUTATIONAL)(-[45X])?\b(?!-)|\bBINARY\b"),
    ("POINTER / ADDRESS OF", r"\b(POINTER|PROCEDURE-POINTER|FUNCTION-POINTER)\b|\bADDRESS\s+OF\b"),
    ("LENGTH OF", r"\bLENGTH\s+OF\b"),
    ("SIGN / SEPARATE", r"\bSIGN\s+(IS\s+)?(LEADING|TRAILING)\b|\bSEPARATE\s+CHARACTER\b"),
    ("JUSTIFIED", r"\bJUST(IFIED)?\b"),
    ("BLANK WHEN ZERO", r"\bBLANK\s+WHEN\s+ZERO\b"),
    ("EXTERNAL / GLOBAL", r"\b(EXTERNAL|GLOBAL)\b"),
    ("LOCAL-STORAGE", r"\bLOCAL-STORAGE\b"),
    ("LINKAGE SECTION", r"\bLINKAGE\s+SECTION\b"),
    ("SPECIAL-NAMES", r"\bSPECIAL-NAMES\b"),
    ("nivel 88", r"(?<![\w-])88\s+[A-Z]"),
    ("PIC editado (Z * $ , CR DB)", r"\bPIC(TURE)?\s+(IS\s+)?[^\s.]*[Z*$,+][^\s]*|\bPIC(TURE)?\s+(IS\s+)?\S*(CR|DB)\b"),
    ("EVALUATE", r"(?<![\w-])EVALUATE\b"),
    ("PERFORM THRU", r"\bPERFORM\s+[\w-]+\s+(THRU|THROUGH)\b"),
    ("PERFORM VARYING", r"\bVARYING\b"),
    ("GO TO", r"(?<![\w-])GO\s+TO\b"),
    ("CALL", r"(?<![\w-])CALL\s+[\"'A-Z]"),
    ("CORRESPONDING", r"\bCORR(ESPONDING)?\b"),
    ("INITIALIZE", r"(?<![\w-])INITIALIZE\b"),
    ("SET", r"(?<![\w-])SET\s+[A-Z]"),
    ("ACCEPT", r"(?<![\w-])ACCEPT\s+[A-Z]"),
    ("FUNCTION intrínseca", r"\bFUNCTION\s+[A-Z]"),
    ("modificación de referencia", r"[\w)]\s?\(\s*[\w+\-]+\s*:\s*[\w+\-]*\s*\)"),
    ("ON SIZE ERROR", r"\bSIZE\s+ERROR\b"),
    ("ON EXCEPTION / OVERFLOW", r"\bON\s+(EXCEPTION|OVERFLOW)\b"),
    ("NEXT SENTENCE", r"\bNEXT\s+SENTENCE\b"),
    ("EXIT PERFORM/PARAGRAPH/SECTION", r"\bEXIT\s+(PERFORM|PARAGRAPH|SECTION)\b"),
    ("DISPLAY UPON", r"\bUPON\b"),
    ("figurativas (HIGH-VALUES, ALL ...)", r"\b(HIGH-VALUES?|LOW-VALUES?|QUOTES?)\b|\bALL\s+[\"']"),
    ("directivas (>>, CBL, PROCESS)", r"^\s*(>>|CBL\s|PROCESS\s)"),
    ("EXHIBIT / READY TRACE", r"\bEXHIBIT\b|\bREADY\s+TRACE\b"),
]

DELPHI_CONSTRUCTS = [
    ("asm", r"\basm\b"),
    ("deprecated 'mensaje'", r"\b(deprecated|experimental)\s*''"),
    ("dispinterface / COM", r"\bdispinterface\b|\bsafecall\b"),
    ("class helper / record helper", r"\b(class|record)\s+helper\b"),
    ("class operator", r"\bclass\s+operator\b"),
    ("métodos anónimos", r"(:=|\(|,)\s*(procedure|function)\b"),
    ("reference to", r"\breference\s+to\b"),
    ("atributos [Atributo]", r"^\s*\[\s*[A-Za-z_][\w.]*\s*(\(|\]|,)"),
    ("genéricos", r"\b[A-Za-z_]\w*\s*<\s*[A-Za-z_][\w.]*(\s*,\s*[A-Za-z_][\w.]*)*\s*(<[^<>]*>)?\s*>"),
    ("var en línea", r"^\s*(var|const)\s+\w+(\s*,\s*\w+)*\s*(:\s*[^;=]+)?\s*:=|\bfor\s+var\b"),
    ("for..in", r"\bfor\s+(var\s+)?\w+(\s*:\s*\w+)?\s+in\b"),
    ("interfaces", r"=\s*interface\b"),
    ("class of", r"\bclass\s+of\b"),
    ("clases", r"=\s*class\b(?!\s+of\b)"),
    ("class var/function/procedure", r"\bclass\s+(var|function|procedure|property|constructor|destructor)\b"),
    ("constructor / destructor", r"\b(constructor|destructor)\b"),
    ("propiedades", r"\bproperty\b"),
    ("virtual / override / abstract", r"\b(virtual|override|abstract|dynamic|reintroduce)\s*;"),
    ("overload", r"\boverload\s*;"),
    ("inherited", r"\binherited\b"),
    ("on E: Exception do", r"\bon\s+\w+\s*:\s*[\w.]+\s+do\b"),
    ("try..except", r"\bexcept\b"),
    ("try..finally", r"\bfinally\b"),
    ("raise", r"\braise\b"),
    ("is / as", r"\b\w+\s+(is|as)\s+[A-Za-z_]\w*"),
    ("record", r"=\s*(packed\s+)?record\b"),
    ("with", r"\bwith\b[^;]*?\bdo\b"),
    ("case..of", r"\bcase\b[^;]*?\bof\b"),
    ("conjuntos (set of, in [..])", r"\bset\s+of\b|\bin\s*\["),
    ("arreglos dinámicos (array of)", r"\barray\s+of\b"),
    ("punteros (^ @)", r"\^\s*[A-Za-z_]|[A-Za-z_\]]\s*\^|@\s*[A-Za-z_]"),
    ("tipos procedurales (of object)", r"\bof\s+object\b"),
    ("Variant / OleVariant", r"\b(Variant|OleVariant)\b"),
    ("goto / label", r"\bgoto\b|^\s*label\b"),
    ("threadvar / resourcestring", r"\b(threadvar|resourcestring)\b"),
    ("initialization / finalization", r"\b(initialization|finalization)\b"),
    ("exit / break / continue", r"\b(exit|break|continue)\b"),
    ("uses con nombres con punto", r"\buses\b[^;]*?\b\w+\.\w+"),
    ("VCL / FMX", r"\bVcl\.\w+|\bFMX\.\w+|\b(Forms|Dialogs|Controls|Graphics)\b"),
    ("caracteres #nn", r"#\$?[0-9A-Fa-f]+"),
    ("library / package", r"^\s*(library|package)\s+\w"),
    ("directivas {$IFDEF ...}", r"\{\$(IF|IFDEF|IFNDEF|ELSE|ELSEIF|ENDIF|IFEND|DEFINE|UNDEF)\b"),
    ("include {$I}", r"\{\$(I|INCLUDE)\s"),
    ("otras directivas {$...}", r"\{\$[A-Z]"),
]

COMPILED = {
    "cobol": [(name, re.compile(rx, re.IGNORECASE | re.MULTILINE)) for name, rx in COBOL_CONSTRUCTS],
    "delphi": [(name, re.compile(rx, re.IGNORECASE | re.MULTILINE)) for name, rx in DELPHI_CONSTRUCTS],
}


def decode(raw):
    if raw.startswith(b"\xef\xbb\xbf"):
        raw = raw[3:]
    try:
        return raw.decode("utf-8"), "utf-8"
    except UnicodeDecodeError:
        return raw.decode("latin-1"), "latin-1"


def is_fixed_cobol(lines):
    candidates = [line for line in lines if line.strip()]
    if not candidates:
        return False
    fixed = 0
    for line in candidates[:400]:
        head = line[:6]
        if len(line) > 6 and all(ch.isdigit() or ch == " " for ch in head):
            fixed += 1
    return fixed / min(len(candidates), 400) >= 0.6


STRING_RX = re.compile(r"\"[^\"\n]*\"|'[^'\n]*'")


def clean_cobol(text):
    lines = text.split("\n")
    fixed = is_fixed_cobol(lines)
    out = []
    for line in lines:
        line = line.rstrip("\r")
        if fixed:
            indicator = line[6:7]
            if indicator in ("*", "/"):
                out.append("")
                continue
            body = line[7:72]
            if indicator in ("D", "d"):
                body = ""
        else:
            stripped = line.lstrip()
            if stripped.startswith("*") and not stripped.startswith("*>"):
                out.append("")
                continue
            body = line
        position = body.find("*>")
        if position >= 0:
            body = body[:position]
        out.append(STRING_RX.sub('""', body))
    return out


def clean_delphi(text):
    out = []
    i = 0
    n = len(text)
    while i < n:
        ch = text[i]
        if ch == "'":
            j = i + 1
            while j < n:
                if text[j] == "'":
                    if j + 1 < n and text[j + 1] == "'":
                        j += 2
                        continue
                    break
                if text[j] == "\n":
                    break
                j += 1
            out.append("''")
            i = j + 1
        elif ch == "{":
            j = text.find("}", i + 1)
            j = n if j < 0 else j
            chunk = text[i:j + 1]
            if chunk.startswith("{$"):
                out.append(chunk.replace("\n", " ") + "\n" * chunk.count("\n"))
            else:
                out.append(" " + "\n" * chunk.count("\n"))
            i = j + 1
        elif ch == "(" and i + 1 < n and text[i + 1] == "*":
            j = text.find("*)", i + 2)
            j = n if j < 0 else j + 1
            chunk = text[i:j + 1]
            out.append(" " + "\n" * chunk.count("\n"))
            i = j + 1
        elif ch == "/" and i + 1 < n and text[i + 1] == "/":
            j = text.find("\n", i)
            j = n if j < 0 else j
            i = j
        else:
            out.append(ch)
            i += 1
    return "".join(out).split("\n")


def clean(language, text):
    return clean_cobol(text) if language == "cobol" else clean_delphi(text)


def scan(language, cleaned_lines):
    joined = "\n".join(cleaned_lines)
    found = {}
    for name, rx in COMPILED[language]:
        count = sum(1 for _ in rx.finditer(joined))
        if count:
            found[name] = count
    return found


def attribute(language, cleaned_lines, line):
    if not line or line < 1 or line > len(cleaned_lines):
        return None
    windows = [cleaned_lines[line - 1], " ".join(cleaned_lines[max(0, line - 4):line])]
    for text in windows:
        for name, rx in COMPILED[language]:
            if rx.search(text):
                return name
    return None


SYNTAX_RX = re.compile(r"línea (\d+), columna (\d+): (.*)", re.S)
QUOTED_RX = re.compile(r"'([^']*)'")


def normalize_message(message):
    def token(match):
        value = match.group(1).strip()
        if re.fullmatch(r"[A-Za-z][A-Za-z0-9-]{0,24}", value):
            return "'" + value.upper() + "'"
        if re.fullmatch(r"[^\w\s]{1,3}", value):
            return "'" + value + "'"
        return "'<tok>'"

    message = message.strip().split("\n")[0]
    message = QUOTED_RX.sub(token, message)
    message = re.sub(r"'<tok>'.*$", "'<tok>'", message)
    message = re.sub(r"\b\d+\b", "N", message)
    return message[:160]


KEYWORDS = set("""
ACCEPT ACCESS ADD ADDRESS ADVANCING AFTER ALL ALPHABETIC ALSO ALTER AND ANY ARE AREA ASCENDING ASSIGN AT AUTHOR BEFORE BINARY BLANK BY CALL CANCEL
CHARACTER CHARACTERS CLASS CLOSE COMP COMP-3 COMP-5 COMPUTATIONAL COMPUTE CONFIGURATION CONTINUE CONVERTING COPY CORR CORRESPONDING COUNT DATA
DELETE DELIMITED DELIMITER DEPENDING DESCENDING DISPLAY DIVIDE DIVISION DOWN ELSE END END-ADD END-CALL END-COMPUTE END-DELETE END-DIVIDE
END-EVALUATE END-EXEC END-IF END-MULTIPLY END-PERFORM END-READ END-RETURN END-REWRITE END-SEARCH END-START END-STRING END-SUBTRACT
END-UNSTRING END-WRITE ENTRY ENVIRONMENT EQUAL ERROR EVALUATE EXCEPTION EXEC EXIT EXTEND FALSE FD FILE FILE-CONTROL FILLER FROM FUNCTION
GIVING GO GOBACK GREATER HIGH-VALUE HIGH-VALUES IDENTIFICATION IF IN INDEX INDEXED INITIALIZE INPUT INPUT-OUTPUT INSPECT INTO INVALID IS
JUST JUSTIFIED KEY LEADING LENGTH LESS LINKAGE LOW-VALUE LOW-VALUES MERGE MOVE MULTIPLY NEXT NOT NUMERIC OCCURS OF OFF OMITTED ON OPEN OR
ORGANIZATION OTHER OUTPUT OVERFLOW PERFORM PIC PICTURE POINTER PROCEDURE PROGRAM PROGRAM-ID READ RECORD REDEFINES REFERENCE RELEASE
REMAINDER RENAMES REPLACING RETURN RETURNING REWRITE ROUNDED RUN SEARCH SECTION SELECT SENTENCE SEPARATE SET SIGN SIZE SORT SPACE SPACES
SPECIAL-NAMES START STOP STRING SUBTRACT TALLYING THAN THEN THROUGH THRU TIMES TO TRAILING TRUE UNSTRING UNTIL UP UPON USAGE USING VALUE
VALUES VARYING WHEN WITH WORKING-STORAGE WRITE ZERO ZEROES ZEROS CICS SQL
absolute abstract and array as asm begin case class const constructor destructor dispinterface div do downto dynamic else end except exports
file finalization finally for function goto helper if implementation in inherited initialization inline interface is label library mod nil not
object of on operator or out overload override packed private procedure program property protected public published raise record reference
reintroduce repeat resourcestring set shl shr strict string then threadvar to try type unit until uses var virtual while with xor
""".split())
KEYWORDS_LOWER = {k.lower() for k in KEYWORDS}
SHAPE_RX = re.compile(r"[A-Za-z_][\w-]*|\d+(?:\.\d+)?|\"\"|''|\S")


def shape(text):
    parts = []
    for token in SHAPE_RX.findall(text or ""):
        if token[0].isdigit():
            parts.append("N")
        elif token[0].isalpha() or token[0] == "_":
            parts.append(token.upper() if token.lower() in KEYWORDS_LOWER else "id")
        else:
            parts.append(token)
    return " ".join(parts)[:90]


def template(message):
    words = []
    for index, token in enumerate(re.split(r"(\s+)", message or "")):
        bare = token.strip(".,;:()'\"")
        if not bare or token.isspace():
            words.append(token)
        elif re.fullmatch(r"\d+", bare):
            words.append(token.replace(bare, "N"))
        elif index == 0 and bare not in KEYWORDS and (re.fullmatch(r"[A-Z0-9][A-Z0-9-]+", bare) or re.search(r"[a-z][A-Z]|^[A-Z]{2,}[a-z]|^[a-z]+[A-Z]", bare)):
            words.append(token.replace(bare, "<id>"))
        elif index > 0 and re.search(r"[A-Z]", bare) and bare not in KEYWORDS and not re.fullmatch(r"[A-Z][a-záéíóúñ]+", bare):
            words.append(token.replace(bare, "<id>"))
        else:
            words.append(token)
    return "".join(words)[:140]


PANIC_RX = re.compile(r"panicked at ([^\n]*?):(\d+):\d+:?\s*\n?([^\n]*)")


def classify(returncode, stdout, stderr, timed_out):
    if timed_out:
        return "timeout", {"kind": "hard"}
    panic = PANIC_RX.search(stderr or "")
    if returncode == 0 and not panic:
        return "ok", {}
    detail = {}
    if panic:
        detail["panicAt"] = f"{panic.group(1)}:{panic.group(2)}"
        detail["panicMessage"] = normalize_message(panic.group(3))
    if "overflowed its stack" in (stderr or ""):
        detail["panicAt"] = "stack overflow"
        return "panic", detail
    if returncode is not None and (returncode < 0 or returncode in (101, 134, 137, 139)):
        detail.setdefault("panicAt", f"exit {returncode}")
        return "panic", detail
    message = (stderr or "").strip()
    for line in message.split("\n"):
        if line.startswith("error:"):
            message = line[len("error:"):].strip()
            break
    detail["message"] = message[:300]
    if "no pudo procesar la entrada" in message or panic:
        return "panic", detail
    if message == "timeout" or message.endswith(": timeout"):
        detail["kind"] = "engine"
        return "timeout", detail
    if re.search(r"máximo es|supera|más de \d+ archivos|Anidamiento mayor", message):
        return "limit_exceeded", detail
    return "parse_error", detail


def run_engine(args, stdin_bytes, timeout):
    started = time.monotonic()
    try:
        proc = subprocess.run(
            args,
            input=stdin_bytes,
            capture_output=True,
            timeout=timeout,
        )
        elapsed = int((time.monotonic() - started) * 1000)
        return proc.returncode, proc.stdout.decode("utf-8", "replace"), proc.stderr.decode("utf-8", "replace"), False, elapsed
    except subprocess.TimeoutExpired:
        elapsed = int((time.monotonic() - started) * 1000)
        return None, "", "", True, elapsed


SAFE_NAME = re.compile(r"[^A-Za-z0-9._-]")


def safe_file_name(path):
    base = os.path.basename(path)
    base = SAFE_NAME.sub("_", base)[:100]
    return base or "input"


def extension(path):
    base = os.path.basename(path)
    if "." not in base[1:]:
        return ""
    return base.rsplit(".", 1)[1].lower()


def walk(root):
    result = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if not d.startswith("."))
        for name in sorted(filenames):
            full = os.path.join(dirpath, name)
            if os.path.isfile(full) and not os.path.islink(full):
                result.append(full)
    return sorted(result)


def select_single(repo, corpus_root, manifest):
    language = repo["language"]
    programs = set(manifest["programExtensions"][language])
    caps = repo["single"].get("maxFilesPerInclude", {})
    base = os.path.join(corpus_root, repo["name"])
    chosen = []
    seen = set()
    for include in repo["single"]["include"]:
        root = os.path.normpath(os.path.join(base, include))
        if not root.startswith(base) or not os.path.isdir(root):
            continue
        files = [f for f in walk(root) if extension(f) in programs]
        cap = caps.get(include)
        if cap:
            files = files[:cap]
        for f in files:
            if f not in seen:
                seen.add(f)
                chosen.append(f)
    return [(os.path.relpath(f, base), f) for f in chosen]


def expand_projects(repo, corpus_root, manifest):
    language = repo["language"]
    accepted = set(manifest["extensions"][language])
    base = os.path.join(corpus_root, repo["name"])
    projects = []
    for spec in repo.get("projects", []):
        if "perSubdir" in spec:
            parent = os.path.join(base, spec["perSubdir"])
            if not os.path.isdir(parent):
                continue
            subdirs = sorted(d for d in os.listdir(parent) if os.path.isdir(os.path.join(parent, d)))
            subdirs = [d for d in subdirs if any(extension(f) in accepted for f in walk(os.path.join(parent, d)))]
            for d in subdirs[: spec.get("maxProjects", len(subdirs))]:
                projects.append({"name": f"{spec['perSubdir']}/{d}", "root": os.path.join(spec["perSubdir"], d), "include": ["."]})
        else:
            projects.append({"name": spec["name"], "root": spec["root"], "include": spec.get("include", ["."])})
    for project in projects:
        root = os.path.normpath(os.path.join(base, project["root"]))
        files = []
        for include in project["include"]:
            folder = os.path.normpath(os.path.join(root, include))
            if not folder.startswith(base) or not os.path.isdir(folder):
                continue
            files.extend(f for f in walk(folder) if extension(f) in accepted)
        project["files"] = sorted(set(files))
        project["absRoot"] = root
    return [p for p in projects if p["files"]]


def fit_limits(text):
    lines = text.split("\n")[:MAX_LINES]
    while lines and len("\n".join(lines).encode("utf-8")) > MAX_BYTES:
        lines = lines[: max(1, int(len(lines) * 0.9))] if len(lines) > 50 else lines[:-1]
    return "\n".join(lines)


GENERATED_RX = re.compile(r"(?i:auto-?generated|\bgenerated\s+(by|with|from)\b|do\s+not\s+edit\s+(this\s+file\s+)?(manually|by\s+hand)|generado\s+(por|con|automáticamente))|DO NOT EDIT")
FORM_RX = re.compile(r"\{\$R\s+\*\.(dfm|lfm|fmx|xfm)\s*\}", re.I)
DELPHI_TEST_RX = re.compile(r"\buses\b[^;]*?\b(DUnitX\.TestFramework|TestFramework|fpcunit|testregistry|TestInsight\.[\w.]+)\s*[,;]", re.I | re.S)
DESIGN_RX = re.compile(r"\buses\b[^;]*?\b(DesignIntf|DesignEditors|ToolsAPI|PropEdits|ComponentEditors|LazIDEIntf)\s*[,;]", re.I | re.S)
REGISTER_RX = re.compile(r"\bRegisterComponents\s*\(", re.I)
REGISTER_UNIT_RX = re.compile(r"(Reg|Register|Registration)\.(pas|dpr|inc)$", re.I)
TEST_DIRS = {"test", "tests", "unittests", "unittest"}


def exclusion(language, rel, text):
    head = "\n".join(text.split("\n")[:40])
    if GENERATED_RX.search(head):
        return "generado"
    if language == "delphi" and FORM_RX.search(text):
        return "interfaz"
    if language == "delphi" and (DESIGN_RX.search(text) or (REGISTER_UNIT_RX.search(rel) and REGISTER_RX.search(text))):
        return "diseño"
    parts = [p.lower() for p in rel.replace("\\", "/").split("/")[:-1]]
    if any(p in TEST_DIRS for p in parts) and "resources" not in parts:
        return "pruebas"
    if language == "delphi" and DELPHI_TEST_RX.search(text):
        return "pruebas"
    return None


GAP_PREFIX_RX = re.compile(r"^[\w$.<>-]+(?:\s*,\s*[\w$.<>-]+)*:\s+")
GAP_TAIL_RX = re.compile(r";\s+(se |no se |el código generado|tradúzcalo|hay que|revisar).*$", re.I | re.S)


def gap_construct(message):
    message = GAP_TAIL_RX.sub("", (message or "").split(". Bloqueante:")[0])
    return template(GAP_PREFIX_RX.sub("", message))


def single_task(repo, rel, path, target, timeout, language, mode="single"):
    raw = open(path, "rb").read()
    text, encoding = decode(raw)
    if mode == "truncated":
        text = fit_limits(text)
    data = text.encode("utf-8")
    lines = text.count("\n") + (0 if text.endswith("\n") or not text else 1)
    args = [ENGINE, "translate", "--from", language, "--to", target, "--report", "--file-name", safe_file_name(rel)]
    returncode, stdout, stderr, timed_out, elapsed = run_engine(args, data, timeout)
    status, detail = classify(returncode, stdout, stderr, timed_out)
    record = {
        "repo": repo["name"],
        "mode": mode,
        "unit": rel,
        "target": target,
        "status": status,
        "ms": elapsed,
        "lines": lines,
        "bytes": len(data),
        "encoding": encoding,
        "exclusion": exclusion(language, rel, text),
    }
    record.update(detail)
    if status == "ok":
        try:
            value = json.loads(stdout)
            metrics = value.get("metrics", {})
            report = value.get("result", {}).get("report", {})
            record["coverage"] = metrics.get("coverage")
            record["statements"] = metrics.get("statements", 0)
            record["statementsTranslated"] = metrics.get("statementsTranslated", 0)
            record["engineMs"] = metrics.get("totalMs")
            warnings = collections.Counter(w.get("code", "?") for w in report.get("warnings", []))
            record["warnings"] = dict(warnings)
            record["rules"] = {r.get("id", "?"): r.get("count", 0) for r in report.get("rulesApplied", [])}
            samples = {}
            for w in report.get("warnings", []):
                samples.setdefault(w.get("code", "?"), w.get("message", "")[:160])
            record["warningMessages"] = samples
            record["warningTemplates"] = dict(collections.Counter(f"{w.get('code', '?')}: {template(w.get('message', ''))}" for w in report.get("warnings", [])))
            record["gaps"] = dict(collections.Counter(
                f"{w.get('code', '?')}\t{gap_construct(w.get('message', ''))}"
                for w in report.get("warnings", []) if w.get("severity") != "info"
            ))
        except (ValueError, AttributeError):
            record["status"] = "panic"
            record["panicAt"] = "salida JSON inválida"
    return record


def project_task(repo, project, target, timeout, language, workdir):
    key = SAFE_NAME.sub("_", f"{repo['name']}-{project['name']}")
    source = os.path.join(workdir, "in", key)
    if not os.path.isdir(source):
        os.makedirs(source, exist_ok=True)
        for f in project["files"]:
            rel = os.path.relpath(f, project["absRoot"])
            dest = os.path.join(source, rel)
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            text, _ = decode(open(f, "rb").read())
            with open(dest, "w", encoding="utf-8") as handle:
                handle.write(text)
    out = os.path.join(workdir, "out", f"{key}-{target}")
    shutil.rmtree(out, ignore_errors=True)
    os.makedirs(os.path.dirname(out), exist_ok=True)
    lines = 0
    size = 0
    for f in project["files"]:
        raw = open(f, "rb").read()
        size += len(raw)
        lines += raw.count(b"\n")
    args = [ENGINE, "project", "--from", language, "--to", target, "--dir", source, "--out", out, "--name", SAFE_NAME.sub("_", project["name"])[:60], "--report"]
    returncode, stdout, stderr, timed_out, elapsed = run_engine(args, b"", timeout)
    status, detail = classify(returncode, stdout, stderr, timed_out)
    record = {
        "repo": repo["name"],
        "mode": "project",
        "unit": project["name"],
        "target": target,
        "status": status,
        "ms": elapsed,
        "files": len(project["files"]),
        "lines": lines,
        "bytes": size,
    }
    record.update(detail)
    if status == "ok":
        try:
            value = json.loads(stdout)
            metrics = value.get("metrics", {})
            report = value.get("result", {}).get("report", {})
            record["coverage"] = metrics.get("coverage")
            record["statements"] = metrics.get("statements", 0)
            record["statementsTranslated"] = metrics.get("statementsTranslated", 0)
            record["generatedFiles"] = len(value.get("result", {}).get("files", []))
            record["warnings"] = dict(collections.Counter(w.get("code", "?") for w in report.get("warnings", [])))
            record["warningTemplates"] = dict(collections.Counter(f"{w.get('code', '?')}: {template(w.get('message', ''))}" for w in report.get("warnings", [])))
            record["rules"] = {r.get("id", "?"): r.get("count", 0) for r in report.get("rulesApplied", [])}
            record["graphEdges"] = len(report.get("graph", {}).get("edges", []))
            record["ignored"] = len(report.get("ignored", []))
        except (ValueError, AttributeError):
            record["status"] = "panic"
            record["panicAt"] = "salida JSON inválida"
    shutil.rmtree(out, ignore_errors=True)
    return record


UNIT_RX = re.compile(r"\bunit\s+([\w.]+)\s*;", re.I)
USES_RX = re.compile(r"\buses\s+([^;]+);", re.I)
TYPE_DECL_RX = re.compile(r"\b([TI]\w+)\s*=\s*(?:packed\s+)?(?:class|interface|record|object)\b", re.I)
CROSS_UNIT_RX = re.compile(r"(?:heredado de |sin heredar de |redefine un método de |El tipo )(\w+)|es un miembro de (\w+)")
PASCAL_COMMENTS_RX = re.compile(r"\{[^}]*\}|\(\*.*?\*\)|//[^\n]*", re.S)
UNITS_BATCH = 12
UNITS_CONTEXT = 64
UNITS_MODE = "units"


def units_inventory(base):
    info = {}
    declared = collections.defaultdict(set)
    for path in walk(base):
        if extension(path) not in ("pas", "dpr"):
            continue
        text, _ = decode(open(path, "rb").read())
        data = text.encode("utf-8")
        lines = text.count("\n") + (0 if text.endswith("\n") or not text else 1)
        source = PASCAL_COMMENTS_RX.sub(" ", text)
        unit = UNIT_RX.search(source)
        uses = []
        for clause in USES_RX.findall(source):
            for item in clause.split(","):
                match = re.match(r"\s*([\w.]+)", item)
                if match:
                    uses.append(match.group(1).lower())
        for name in TYPE_DECL_RX.findall(source):
            declared[name.lower()].add(path)
        info[path] = {
            "unit": unit.group(1).lower() if unit else None,
            "uses": uses,
            "fits": len(data) <= MAX_BYTES and lines <= MAX_LINES,
            "lines": lines,
            "bytes": len(data),
            "exclusion": exclusion("delphi", os.path.relpath(path, base), text),
        }
    return info, declared


def units_plan(info, subjects):
    by_unit = collections.defaultdict(list)
    for path, item in info.items():
        if item["unit"] and item["fits"]:
            by_unit[item["unit"]].append(path)
    groups = collections.defaultdict(list)
    for path in subjects:
        item = info[path]
        if item["fits"]:
            groups[(os.path.dirname(path), "" if item["unit"] else path)].append(path)
    batches = []
    for key in sorted(groups):
        siblings = groups[key]
        for start in range(0, len(siblings), UNITS_BATCH):
            chosen = siblings[start:start + UNITS_BATCH]
            included = set(chosen)
            pending = collections.deque(chosen)
            while pending and len(included) < UNITS_CONTEXT:
                path = pending.popleft()
                for unit in info[path]["uses"]:
                    candidates = by_unit.get(unit, [])
                    local = [p for p in candidates if os.path.dirname(p) == os.path.dirname(path)]
                    matches = local or candidates
                    if len(matches) == 1 and matches[0] not in included:
                        included.add(matches[0])
                        pending.append(matches[0])
                        if len(included) == UNITS_CONTEXT:
                            break
            batches.append((chosen, sorted(included)))
    return batches


def units_task(repo, base, info, declared, batch, target, timeout, workdir):
    subjects, context = batch
    with tempfile.TemporaryDirectory(dir=workdir) as tmp:
        source = os.path.join(tmp, "in")
        os.makedirs(source)
        names = {}
        for index, path in enumerate(context):
            names[path] = f"unit{index}.{extension(path)}"
            text, _ = decode(open(path, "rb").read())
            with open(os.path.join(source, names[path]), "w", encoding="utf-8") as handle:
                handle.write(text)
        args = [ENGINE, "project", "--from", "delphi", "--to", target, "--dir", source, "--out", os.path.join(tmp, "out"), "--report"]
        returncode, stdout, stderr, timed_out, elapsed = run_engine(args, b"", timeout)
    status, detail = classify(returncode, stdout, stderr, timed_out)
    files = {}
    if status == "ok":
        try:
            files = {f["path"]: f for f in json.loads(stdout)["result"]["report"]["perFile"]}
        except (ValueError, KeyError, TypeError):
            status = "panic"
            detail = {"panicAt": "salida JSON inválida"}
    records = []
    for path in subjects:
        item = info[path]
        entry = files.get(names[path])
        record = {
            "repo": repo["name"],
            "mode": UNITS_MODE,
            "unit": os.path.relpath(path, base),
            "target": target,
            "status": status,
            "ms": elapsed,
            "files": len(context),
            "lines": item["lines"],
            "bytes": item["bytes"],
            "exclusion": item["exclusion"],
        }
        record.update(detail)
        if status == "ok" and not (entry and entry.get("output")):
            record["status"] = "parse_error"
            record["message"] = "el motor omitió el archivo"
        elif status == "ok":
            others = collections.Counter()
            for warning in entry["warnings"]:
                match = CROSS_UNIT_RX.search(warning["message"])
                if match:
                    name = next(value for value in match.groups() if value).lower()
                    if declared.get(name, set()) - {path}:
                        others[name] += 1
            record["statements"] = entry["statements"]
            record["statementsTranslated"] = entry["statementsTranslated"]
            record["crossUnitWarnings"] = sum(others.values())
        records.append(record)
    return records


def units_oversized(repo, base, info, path, target):
    item = info[path]
    return {
        "repo": repo["name"],
        "mode": UNITS_MODE,
        "unit": os.path.relpath(path, base),
        "target": target,
        "status": "limit_exceeded",
        "ms": 0,
        "files": 0,
        "lines": item["lines"],
        "bytes": item["bytes"],
        "exclusion": item["exclusion"],
        "message": "supera 64 KiB o 5000 líneas",
    }


def analyse_sources(repo, files, language):
    result = {}
    for rel, path in files:
        text, _ = decode(open(path, "rb").read())
        cleaned = clean(language, text)
        result[rel] = {"constructs": scan(language, cleaned), "cleaned": cleaned}
    return result


def pct(part, whole):
    return round(100.0 * part / whole, 1) if whole else 0.0


DEFAULT_TIER = "dificil"


def tier_of(repo):
    return repo.get("tier") or DEFAULT_TIER


def coverage_stats(ok):
    statements = sum(r.get("statements", 0) for r in ok)
    translated = sum(r.get("statementsTranslated", 0) for r in ok)
    return (
        round(sum(r.get("coverage") or 0 for r in ok) / len(ok), 3) if ok else None,
        round(translated / statements, 3) if statements else None,
        statements,
    )


def aggregate_tiers(reference_single, repos):
    info = {repo["name"]: (tier_of(repo), repo["language"]) for repo in repos}
    groups = collections.defaultdict(list)
    for r in reference_single:
        if r["repo"] in info:
            groups[info[r["repo"]]].append(r)
    result = {}
    for (tier, lang), rows in sorted(groups.items()):
        ok = [r for r in rows if r["status"] == "ok"]
        migrable = [r for r in ok if not r.get("exclusion")]
        mean, global_coverage, statements = coverage_stats(ok)
        migrable_mean, migrable_global, migrable_statements = coverage_stats(migrable)
        result.setdefault(tier, {})[lang] = {
            "repos": sorted({r["repo"] for r in rows}),
            "files": len(rows),
            "okFiles": len(ok),
            "okPct": pct(len(ok), len(rows)),
            "statements": statements,
            "avgCoverage": mean,
            "globalCoverage": global_coverage,
            "migrableFiles": len(migrable),
            "migrableStatements": migrable_statements,
            "migrableCoverage": migrable_mean,
            "migrableGlobalCoverage": migrable_global,
        }
    return result


def ratio(part, whole):
    return round(part / whole, 4) if whole else None


def units_figures(rows):
    evaluated = [(u, s) for u, s in rows if u["status"] == "ok"]
    migrable = [(u, s) for u, s in evaluated if not u.get("exclusion")]
    paired = [(u, s) for u, s in evaluated if s and s["status"] == "ok"]
    paired_migrable = [(u, s) for u, s in paired if not u.get("exclusion")]

    def totals(items, index):
        return (
            sum(pair[index].get("statementsTranslated", 0) for pair in items),
            sum(pair[index].get("statements", 0) for pair in items),
        )

    translated, statements = totals(evaluated, 0)
    migrable_translated, migrable_statements = totals(migrable, 0)
    single_translated, single_statements = totals(paired, 1)
    single_migrable_translated, single_migrable_statements = totals(paired_migrable, 1)
    excluded = {}
    for u, _ in evaluated:
        if u.get("exclusion"):
            entry = excluded.setdefault(u["exclusion"], {"files": 0, "statements": 0, "translated": 0})
            entry["files"] += 1
            entry["statements"] += u.get("statements", 0)
            entry["translated"] += u.get("statementsTranslated", 0)
    return {
        "files": len(rows),
        "excludedBySize": sum(1 for u, _ in rows if u["status"] == "limit_exceeded"),
        "failed": sum(1 for u, _ in rows if u["status"] not in ("ok", "limit_exceeded")),
        "evaluated": len(evaluated),
        "statements": statements,
        "translated": translated,
        "coverage": ratio(translated, statements),
        "migrableFiles": len(migrable),
        "migrableStatements": migrable_statements,
        "migrableTranslated": migrable_translated,
        "migrableCoverage": ratio(migrable_translated, migrable_statements),
        "excluded": excluded,
        "crossUnitWarnings": sum(u.get("crossUnitWarnings", 0) for u, _ in evaluated),
        "single": {
            "files": len(paired),
            "statements": single_statements,
            "translated": single_translated,
            "coverage": ratio(single_translated, single_statements),
            "migrableFiles": len(paired_migrable),
            "migrableStatements": single_migrable_statements,
            "migrableTranslated": single_migrable_translated,
            "migrableCoverage": ratio(single_migrable_translated, single_migrable_statements),
        },
    }


def aggregate_units(records, repos, reference):
    singles = {(r["repo"], r["unit"]): r for r in records if r["mode"] == "single" and r["target"] == reference}
    rows = collections.defaultdict(list)
    for r in records:
        if r["mode"] == UNITS_MODE and r["target"] == reference:
            rows[r["repo"]].append((r, singles.get((r["repo"], r["unit"]))))
    if not rows:
        return {}
    info = {repo["name"]: repo for repo in repos}
    by_repo = {}
    tiers = collections.defaultdict(list)
    for name, items in rows.items():
        by_repo[name] = {"tier": tier_of(info[name]), **units_figures(items)}
        tiers[tier_of(info[name])].extend(items)
    everything = [pair for items in rows.values() for pair in items]
    return {
        "target": reference,
        "byRepo": by_repo,
        "byTier": {tier: units_figures(items) for tier, items in sorted(tiers.items())},
        "total": units_figures(everything),
        "byTarget": {
            target: units_figures([(r, None) for r in records if r["mode"] == UNITS_MODE and r["target"] == target])
            for target in sorted({r["target"] for r in records if r["mode"] == UNITS_MODE})
        },
    }


def aggregate(records, sources, manifest, reference):
    repos = manifest["repos"]
    by_repo = {}
    present = {r["repo"] for r in records}
    for repo in repos:
        name = repo["name"]
        if name not in present:
            continue
        single = [r for r in records if r["repo"] == name and r["mode"] == "single" and r["target"] == reference]
        projects = [r for r in records if r["repo"] == name and r["mode"] == "project" and r["target"] == reference]
        statuses = collections.Counter(r["status"] for r in single)
        ok = [r for r in single if r["status"] == "ok"]
        warnings = collections.Counter()
        for r in ok:
            warnings.update(r.get("warnings", {}))
        statements = sum(r.get("statements", 0) for r in ok)
        translated = sum(r.get("statementsTranslated", 0) for r in ok)
        all_targets = [r for r in records if r["repo"] == name]
        migrable = [r for r in ok if not r.get("exclusion")]
        migrable_statements = sum(r.get("statements", 0) for r in migrable)
        excluded = {}
        for r in single:
            if r.get("exclusion"):
                entry = excluded.setdefault(r["exclusion"], {"files": 0, "okFiles": 0, "statements": 0})
                entry["files"] += 1
                if r["status"] == "ok":
                    entry["okFiles"] += 1
                    entry["statements"] += r.get("statements", 0)
        by_repo[name] = {
            "repo": repo["repo"],
            "commit": repo["commit"],
            "license": repo["license"],
            "language": repo["language"],
            "nivel": repo.get("nivel"),
            "tier": tier_of(repo),
            "migrableFiles": len(migrable),
            "migrableCoverage": round(sum(r.get("coverage") or 0 for r in migrable) / len(migrable), 3) if migrable else None,
            "migrableGlobalCoverage": round(sum(r.get("statementsTranslated", 0) for r in migrable) / migrable_statements, 3) if migrable_statements else None,
            "excluded": excluded,
            "files": len(single),
            "lines": sum(r["lines"] for r in single),
            "statuses": dict(statuses),
            "okPct": pct(statuses.get("ok", 0), len(single)),
            "okLinesPct": pct(sum(r["lines"] for r in ok), sum(r["lines"] for r in single)),
            "avgCoverage": round(sum(r.get("coverage") or 0 for r in ok) / len(ok), 3) if ok else None,
            "globalCoverage": round(translated / statements, 3) if statements else None,
            "statements": statements,
            "panicsAnyTarget": sum(1 for r in all_targets if r["status"] == "panic"),
            "timeoutsAnyTarget": sum(1 for r in all_targets if r["status"] == "timeout"),
            "topWarnings": warnings.most_common(8),
            "medianMs": sorted(r["ms"] for r in single)[len(single) // 2] if single else None,
            "projects": [
                {k: r.get(k) for k in ("unit", "status", "files", "lines", "coverage", "statements", "ms", "message", "generatedFiles", "graphEdges", "panicAt")}
                for r in projects
            ],
        }
    by_target = collections.defaultdict(collections.Counter)
    for r in records:
        by_target[f"{r['mode']}:{r['target']}"][r["status"]] += 1
    divergent = []
    grouped = collections.defaultdict(dict)
    for r in records:
        grouped[(r["repo"], r["mode"], r["unit"])][r["target"]] = r["status"]
    for (repo, mode, unit), statuses in sorted(grouped.items()):
        if len(set(statuses.values())) > 1:
            divergent.append({"repo": repo, "mode": mode, "unit": unit, "statuses": statuses})

    reference_single = [r for r in records if r["mode"] == "single" and r["target"] == reference]
    total_files = len(reference_single)
    total_lines = sum(r["lines"] for r in reference_single)
    by_language = collections.defaultdict(lambda: {"files": 0, "lines": 0})
    language_of = {repo["name"]: repo["language"] for repo in repos}
    for r in reference_single:
        lang = language_of[r["repo"]]
        by_language[lang]["files"] += 1
        by_language[lang]["lines"] += r["lines"]

    constructs = {}
    error_buckets = collections.Counter()
    error_bucket_files = collections.defaultdict(list)
    for r in reference_single:
        lang = language_of[r["repo"]]
        info = sources[r["repo"]][r["unit"]]
        for name, count in info["constructs"].items():
            entry = constructs.setdefault((lang, name), {"language": lang, "construct": name, "files": 0, "lines": 0, "occurrences": 0, "blocked": 0, "blockedLines": 0, "okFiles": 0})
            entry["files"] += 1
            entry["lines"] += r["lines"]
            entry["occurrences"] += count
            if r["status"] == "ok":
                entry["okFiles"] += 1
        if r["status"] == "parse_error":
            match = SYNTAX_RX.search(r.get("message", ""))
            line = int(match.group(1)) if match else None
            column = int(match.group(2)) if match else None
            text = match.group(3) if match else r.get("message", "")
            construct = attribute(lang, info["cleaned"], line)
            bucket = construct or f"sintaxis: {normalize_message(text)}"
            r["construct"] = bucket
            r["errorLine"] = line
            r["errorColumn"] = column
            r["errorNormalized"] = normalize_message(text)
            if line and 1 <= line <= len(info["cleaned"]):
                r["errorShape"] = shape(info["cleaned"][line - 1])
            error_buckets[(lang, bucket)] += 1
            error_bucket_files[(lang, bucket)].append(r["lines"])
            if construct:
                entry = constructs.setdefault((lang, construct), {"language": lang, "construct": construct, "files": 0, "lines": 0, "occurrences": 0, "blocked": 0, "blockedLines": 0, "okFiles": 0})
                entry["blocked"] += 1
                entry["blockedLines"] += r["lines"]
    for entry in constructs.values():
        lang_total = by_language[entry["language"]]
        entry["filesPct"] = pct(entry["files"], lang_total["files"])
        entry["linesPct"] = pct(entry["lines"], lang_total["lines"])
        entry["blockedPct"] = pct(entry["blocked"], lang_total["files"])
        entry["blockedLinesPct"] = pct(entry["blockedLines"], lang_total["lines"])

    warning_table = {}
    for r in reference_single:
        if r["status"] != "ok":
            continue
        lang = language_of[r["repo"]]
        for code, count in r.get("warnings", {}).items():
            entry = warning_table.setdefault(code, {"code": code, "language": lang, "files": 0, "lines": 0, "occurrences": 0, "message": r.get("warningMessages", {}).get(code, "")})
            entry["files"] += 1
            entry["lines"] += r["lines"]
            entry["occurrences"] += count
    for entry in warning_table.values():
        lang_total = by_language[entry["language"]]
        entry["filesPct"] = pct(entry["files"], lang_total["files"])
        entry["linesPct"] = pct(entry["lines"], lang_total["lines"])

    templates = collections.Counter()
    template_files = collections.Counter()
    for r in reference_single:
        if r["status"] == "ok":
            for t, n in r.get("warningTemplates", {}).items():
                templates[(language_of[r["repo"]], t)] += n
                template_files[(language_of[r["repo"]], t)] += 1
    project_templates = collections.Counter()
    for r in records:
        if r["mode"] == "project" and r["target"] == reference and r["status"] == "ok":
            for t, n in r.get("warningTemplates", {}).items():
                project_templates[(language_of[r["repo"]], t)] += n

    gaps = {}
    lang_statements = collections.Counter()
    lang_unattributed = collections.Counter()
    for r in reference_single:
        if r["status"] != "ok":
            continue
        lang = language_of[r["repo"]]
        lang_statements[lang] += r.get("statements", 0)
        missing = max(0, r.get("statements", 0) - r.get("statementsTranslated", 0))
        found = sum(r.get("gaps", {}).values())
        if not found:
            lang_unattributed[lang] += missing
        for key, n in r.get("gaps", {}).items():
            code, construct = key.split("\t", 1)
            entry = gaps.setdefault((lang, code, construct), {"language": lang, "code": code, "construct": construct, "occurrences": 0, "files": 0, "repos": set(), "statements": 0.0})
            entry["occurrences"] += n
            entry["files"] += 1
            entry["repos"].add(r["repo"])
            entry["statements"] += missing * n / found
    gap_table = []
    for entry in sorted(gaps.values(), key=lambda e: (-e["statements"], -e["occurrences"])):
        total = lang_statements[entry["language"]]
        gap_table.append({
            **entry,
            "repos": sorted(entry["repos"]),
            "statements": round(entry["statements"], 1),
            "gainPct": round(100.0 * entry["statements"] / total, 2) if total else 0.0,
        })

    error_table = []
    for (lang, bucket), count in error_buckets.most_common():
        lines = sum(error_bucket_files[(lang, bucket)])
        error_table.append({
            "language": lang,
            "bucket": bucket,
            "files": count,
            "filesPct": pct(count, by_language[lang]["files"]),
            "lines": lines,
            "linesPct": pct(lines, by_language[lang]["lines"]),
        })

    failures = []
    for r in records:
        if r["status"] in ("panic", "timeout"):
            failures.append({k: r.get(k) for k in ("repo", "mode", "unit", "target", "status", "ms", "lines", "panicAt", "panicMessage", "message", "kind")})

    return {
        "byRepo": by_repo,
        "byTier": aggregate_tiers(reference_single, repos),
        "units": aggregate_units(records, repos, reference),
        "byTarget": {k: dict(v) for k, v in sorted(by_target.items())},
        "divergentAcrossTargets": divergent,
        "totals": {"files": total_files, "lines": total_lines, "byLanguage": dict(by_language)},
        "constructs": sorted(constructs.values(), key=lambda e: (-e["blocked"], -e["files"])),
        "parseErrorBuckets": error_table,
        "warnings": sorted(warning_table.values(), key=lambda e: (-e["files"], -e["occurrences"])),
        "failures": failures,
        "gaps": {
            "statements": dict(lang_statements),
            "unattributed": dict(lang_unattributed),
            "ranking": gap_table,
        },
        "warningTemplates": [
            {"language": lang, "template": t, "files": template_files[(lang, t)], "occurrences": n}
            for (lang, t), n in sorted(templates.items(), key=lambda item: -template_files[item[0]])[:60]
        ],
        "projectWarningTemplates": [
            {"language": lang, "template": t, "occurrences": n}
            for (lang, t), n in project_templates.most_common(40)
        ],
        "errorShapes": [
            {"language": lang, "construct": construct, "shape": sh, "files": n}
            for (lang, construct, sh), n in collections.Counter(
                (language_of[r["repo"]], r.get("construct"), r.get("errorShape")) for r in reference_single if r["status"] == "parse_error"
            ).most_common(60)
        ],
        "truncated": dict(collections.Counter(r["status"] for r in records if r["mode"] == "truncated" and r["target"] == reference)),
        "truncatedErrors": [
            {"language": lang, "message": m, "files": n}
            for (lang, m), n in collections.Counter(
                (language_of[r["repo"]], normalize_message((SYNTAX_RX.search(r.get("message", "")) or SYNTAX_RX.search("línea 0, columna 0: " + r.get("message", ""))).group(3)))
                for r in records if r["mode"] == "truncated" and r["target"] == reference and r["status"] == "parse_error"
            ).most_common(20)
        ],
        "parseErrorMessages": [
            {"language": lang, "message": message, "construct": construct, "files": count}
            for (lang, message, construct), count in collections.Counter(
                (language_of[r["repo"]], r.get("errorNormalized"), r.get("construct")) for r in reference_single if r["status"] == "parse_error"
            ).most_common(60)
        ],
    }


def md_table(headers, rows):
    out = ["| " + " | ".join(headers) + " |", "| " + " | ".join("---" for _ in headers) + " |"]
    for row in rows:
        out.append("| " + " | ".join(str(c).replace("|", "\\|") for c in row) + " |")
    return "\n".join(out)


def as_pct(value):
    return f"{round(100 * value, 1)} %" if value is not None else "-"


def render_tiers(by_tier):
    if not by_tier:
        return []
    out = ["## Por tier (modo archivo suelto)", ""]
    out.append(f"Campo `tier` del manifiesto; los repos sin él cuentan como `{DEFAULT_TIER}`. Cobertura global: sentencias traducidas sobre reconocidas en los archivos ok. Cobertura media: promedio por archivo ok. Migrable: lo mismo sin los archivos excluidos.")
    out.append("")
    rows = []
    for tier, langs in sorted(by_tier.items()):
        for lang, data in sorted(langs.items()):
            rows.append([
                tier, lang, len(data["repos"]), data["files"], f"{data['okPct']}%", data["statements"],
                as_pct(data["globalCoverage"]), as_pct(data["avgCoverage"]),
                data["migrableFiles"], as_pct(data["migrableGlobalCoverage"]), as_pct(data["migrableCoverage"]),
            ])
    out.append(md_table(["tier", "lenguaje", "repos", "archivos", "ok", "sentencias", "cobertura global", "cobertura media", "archivos migrables", "migrable global", "migrable media"], rows))
    out.append("")
    for lang in sorted({lang for langs in by_tier.values() for lang in langs}):
        parts = [f"{tier}: {as_pct(langs[lang]['globalCoverage'])} (migrable {as_pct(langs[lang]['migrableGlobalCoverage'])})" for tier, langs in sorted(by_tier.items()) if lang in langs]
        out.append(f"- {lang}, cobertura global por tier: " + "; ".join(parts) + ".")
    out.append("")
    return out


def as_pct2(value):
    return f"{100 * value:.2f} %" if value is not None else "-"


def units_row(label, data):
    single = data["single"]
    return [
        label, data["files"], data["excludedBySize"], data["failed"], data["evaluated"],
        data["statements"], data["migrableStatements"],
        as_pct2(data["migrableCoverage"]), as_pct2(data["coverage"]),
        as_pct2(single["migrableCoverage"]), as_pct2(single["coverage"]), single["files"],
    ]


UNITS_HEADERS = ["", "archivos", "excluidos por tamaño", "fallidos", "evaluados", "sentencias evaluadas", "de ellas migrables", "migrable en proyecto", "total en proyecto", "migrable suelto", "total suelto", "evaluados también sueltos"]


def render_units(units):
    if not units:
        return []
    out = [f"## Delphi en modo proyecto por repo (cifra oficial, destino {units['target']})", ""]
    out.append("Cada archivo evaluado se traduce una sola vez, dentro de su lote: hasta 12 archivos de la misma carpeta más la clausura de sus `uses` en el repo, con tope de 64 archivos. Los archivos que dan contexto y no son parte del corpus de archivo suelto no se cuentan. Cobertura = sentencias traducidas / sentencias evaluadas, global y no promedio por archivo. Migrable excluye los archivos de las reglas de `exclusion` (la unit completa, también si mezcla interfaz y lógica). Fallidos: el motor no produjo salida para el archivo. Excluidos por tamaño: más de 64 KiB o 5000 líneas, no se evalúan. Las columnas de archivo suelto usan los mismos archivos evaluados en proyecto.")
    out.append("")
    rows = [units_row(name, data) for name, data in units["byRepo"].items()]
    rows += [units_row(f"**tier {tier}**", data) for tier, data in units["byTier"].items()]
    rows.append(units_row("**total**", units["total"]))
    out.append(md_table(["repo"] + UNITS_HEADERS[1:], rows))
    out.append("")
    out.append("Archivos evaluados excluidos de la cobertura migrable, por motivo (archivos, sentencias y sentencias traducidas):")
    out.append("")
    rows = []
    for name, data in units["byRepo"].items():
        detail = ", ".join(f"{k} {v['files']} ({v['statements']}, {v['translated']})" for k, v in sorted(data["excluded"].items()))
        rows.append([name, detail or "-", data["crossUnitWarnings"]])
    out.append(md_table(["repo", "excluidos", "avisos de tipos de otra unit"], rows))
    out.append("")
    out.append("Por destino (todos los archivos evaluados, sin cruzar con archivo suelto):")
    out.append("")
    rows = [[target, data["evaluated"], data["failed"], as_pct2(data["migrableCoverage"]), as_pct2(data["coverage"])] for target, data in units["byTarget"].items()]
    out.append(md_table(["destino", "evaluados", "fallidos", "migrable en proyecto", "total en proyecto"], rows))
    out.append("")
    return out


def render_report(summary, meta):
    out = []
    out.append("# Corpus real: reporte")
    out.append("")
    out.append(f"Motor `{meta['engineVersion']}` (imagen construida {meta['engineBuilt']}). Ejecutado {meta['startedAt']} en {meta['elapsedSeconds']} s. Destinos: {', '.join(meta['targets'])}. Referencia para tablas: `{meta['reference']}`. Timeout duro por unidad: {meta['timeoutSeconds']} s.")
    out.append("")
    out.extend(render_units(summary.get("units")))
    out.append("## Por repositorio (modo archivo suelto)")
    out.append("")
    rows = []
    for name, data in summary["byRepo"].items():
        s = data["statuses"]
        top = ", ".join(f"{c} ({n})" for c, n in data["topWarnings"][:4])
        rows.append([
            name, data["language"], data["files"], data["lines"], f"{data['okPct']}%", f"{data['okLinesPct']}%",
            data["avgCoverage"] if data["avgCoverage"] is not None else "-",
            data["globalCoverage"] if data["globalCoverage"] is not None else "-",
            s.get("parse_error", 0), s.get("limit_exceeded", 0), data["panicsAnyTarget"], data["timeoutsAnyTarget"], top or "-",
        ])
    out.append(md_table(["repo", "lenguaje", "archivos", "líneas", "ok", "ok (líneas)", "cobertura media", "cobertura global", "parse_error", "limit_exceeded", "panics (todos los destinos)", "timeouts (todos los destinos)", "top warnings"], rows))
    out.append("")
    out.append("## Cobertura migrable (modo archivo suelto)")
    out.append("")
    out.append("Misma cobertura, sin los archivos excluidos por las reglas de `exclusion` (generado, interfaz, diseño, pruebas). La cobertura media de arriba no cambia.")
    out.append("")
    rows = []
    for name, data in summary["byRepo"].items():
        excluded = ", ".join(f"{k} {v['files']} ({v['statements']} sent.)" for k, v in sorted(data["excluded"].items()))
        rows.append([
            name, data.get("nivel") or "-", data["avgCoverage"] if data["avgCoverage"] is not None else "-",
            data["migrableCoverage"] if data["migrableCoverage"] is not None else "-",
            data["migrableGlobalCoverage"] if data["migrableGlobalCoverage"] is not None else "-",
            data["migrableFiles"], excluded or "-",
        ])
    out.append(md_table(["repo", "nivel", "cobertura media", "cobertura migrable", "migrable global", "archivos ok migrables", "excluidos (archivos y sentencias de los ok)"], rows))
    out.append("")
    out.extend(render_tiers(summary.get("byTier", {})))
    out.append("## Brechas: lo que no se traduce, por código y construcción")
    out.append("")
    out.append("Advertencias de los archivos ok, sin las de severidad info. Las sentencias sin traducir de cada archivo se reparten en partes iguales entre sus advertencias; la ganancia es esa parte sobre todas las sentencias del lenguaje, en puntos de cobertura global. Es una estimación.")
    out.append("")
    for lang in sorted(summary["gaps"]["statements"]):
        out.append(f"### {lang} ({summary['gaps']['statements'][lang]} sentencias, {summary['gaps']['unattributed'].get(lang, 0)} sin traducir y sin advertencia que las explique)")
        out.append("")
        rows = [[g["code"], g["construct"], g["occurrences"], g["statements"], g["files"], len(g["repos"]), g["gainPct"]] for g in summary["gaps"]["ranking"] if g["language"] == lang][:30]
        out.append(md_table(["código", "construcción", "apariciones", "sentencias estimadas", "archivos", "repos", "ganancia (pp)"], rows))
        out.append("")
    out.append("## Por repositorio (modo proyecto)")
    out.append("")
    rows = []
    for name, data in summary["byRepo"].items():
        for p in data["projects"]:
            rows.append([name, p["unit"], p["files"], p["lines"], p["status"], p.get("coverage") if p.get("coverage") is not None else "-", p.get("generatedFiles") or "-", p["ms"], normalize_message(p.get("message") or "")[:100] or "-"])
    out.append(md_table(["repo", "proyecto", "archivos", "líneas", "estado", "cobertura", "generados", "ms", "error"], rows))
    out.append("")
    out.append("## Estados por modo y destino")
    out.append("")
    statuses = ["ok", "parse_error", "limit_exceeded", "timeout", "panic"]
    rows = [[k] + [v.get(s, 0) for s in statuses] for k, v in summary["byTarget"].items()]
    out.append(md_table(["modo:destino"] + statuses, rows))
    out.append("")
    if summary["divergentAcrossTargets"]:
        out.append(f"Unidades con estado distinto según destino: {len(summary['divergentAcrossTargets'])}.")
        out.append("")
        rows = [[d["repo"], d["mode"], d["unit"], ", ".join(f"{t}={s}" for t, s in d["statuses"].items())] for d in summary["divergentAcrossTargets"][:30]]
        out.append(md_table(["repo", "modo", "unidad", "estados"], rows))
        out.append("")
    out.append("## Panics y timeouts")
    out.append("")
    if summary["failures"]:
        rows = [[f["repo"], f["mode"], f["unit"], f["target"], f["status"], f.get("lines"), f.get("ms"), f.get("panicAt") or f.get("kind") or "-", (f.get("panicMessage") or f.get("message") or "")[:100]] for f in summary["failures"]]
        out.append(md_table(["repo", "modo", "unidad", "destino", "estado", "líneas", "ms", "dónde", "mensaje"], rows))
    else:
        out.append("Ninguno.")
    out.append("")
    out.append("## Errores de parseo agrupados")
    out.append("")
    rows = [[e["language"], e["bucket"], e["files"], f"{e['filesPct']}%", f"{e['linesPct']}%"] for e in summary["parseErrorBuckets"][:40]]
    out.append(md_table(["lenguaje", "construcción o mensaje", "archivos", "% archivos", "% líneas"], rows))
    out.append("")
    out.append("## Mensajes de error de parseo más frecuentes")
    out.append("")
    rows = [[e["language"], e["message"], e["construct"], e["files"]] for e in summary["parseErrorMessages"][:40]]
    out.append(md_table(["lenguaje", "mensaje normalizado", "atribuido a", "archivos"], rows))
    out.append("")
    out.append("## Forma de la línea donde falla el parseo")
    out.append("")
    out.append("Identificadores reemplazados por `id`, números por `N`, literales por `\"\"`.")
    out.append("")
    rows = [[e["language"], e["construct"], "`" + (e["shape"] or "-") + "`", e["files"]] for e in summary["errorShapes"][:40]]
    out.append(md_table(["lenguaje", "atribuido a", "forma", "archivos"], rows))
    out.append("")
    out.append("## Archivos sobre el límite, recortados a 64 KiB / 5000 líneas")
    out.append("")
    out.append(", ".join(f"{k}: {v}" for k, v in sorted(summary["truncated"].items())) or "Ninguno.")
    out.append("")
    if summary["truncatedErrors"]:
        rows = [[e["language"], e["message"], e["files"]] for e in summary["truncatedErrors"]]
        out.append(md_table(["lenguaje", "mensaje", "archivos"], rows))
        out.append("")
    out.append("## Warnings por plantilla de mensaje (archivo suelto)")
    out.append("")
    rows = [[e["language"], e["template"], e["files"], e["occurrences"]] for e in summary["warningTemplates"][:50]]
    out.append(md_table(["lenguaje", "código: mensaje", "archivos", "apariciones"], rows))
    out.append("")
    out.append("## Warnings por plantilla de mensaje (modo proyecto)")
    out.append("")
    rows = [[e["language"], e["template"], e["occurrences"]] for e in summary["projectWarningTemplates"][:30]]
    out.append(md_table(["lenguaje", "código: mensaje", "apariciones"], rows))
    out.append("")
    out.append("## Construcciones presentes y bloqueantes")
    out.append("")
    rows = [[c["language"], c["construct"], c["blocked"], f"{c['blockedPct']}%", f"{c['blockedLinesPct']}%", c["files"], f"{c['filesPct']}%", f"{c['linesPct']}%", c["occurrences"]] for c in summary["constructs"]]
    out.append(md_table(["lenguaje", "construcción", "archivos bloqueados", "% archivos bloq.", "% líneas bloq.", "archivos que la usan", "% archivos", "% líneas", "apariciones"], rows))
    out.append("")
    out.append("## Warnings en archivos traducidos")
    out.append("")
    rows = [[w["language"], w["code"], w["files"], f"{w['filesPct']}%", w["occurrences"], w["message"][:110]] for w in summary["warnings"]]
    out.append(md_table(["lenguaje", "código", "archivos", "% archivos", "apariciones", "mensaje del motor"], rows))
    out.append("")
    return "\n".join(out)


def command_fetch_list(args):
    manifest = json.load(open(args.manifest))
    for repo in manifest["repos"]:
        if args.only and repo["name"] not in args.only.split(","):
            continue
        exts = ",".join(manifest["extensions"][repo["language"]])
        print("\t".join([repo["name"], repo["url"], repo["commit"], exts, " ".join(repo.get("prune", []))]))


def command_run(args):
    manifest = json.load(open(args.manifest))
    targets = args.targets.split(",") if args.targets else manifest["targets"]
    timeout = args.timeout or manifest["timeoutSeconds"]
    reference = targets[0]
    started = time.time()
    workdir = args.workdir
    shutil.rmtree(workdir, ignore_errors=True)
    os.makedirs(workdir, exist_ok=True)
    tasks = []
    records = []
    sources = {}
    inventory = {}
    for repo in manifest["repos"]:
        if args.only and repo["name"] not in args.only.split(","):
            continue
        if not os.path.isdir(os.path.join(args.corpus, repo["name"])):
            print(f"falta {repo['name']} en {args.corpus}", file=sys.stderr)
            continue
        files = select_single(repo, args.corpus, manifest)
        sources[repo["name"]] = analyse_sources(repo, files, repo["language"])
        projects = expand_projects(repo, args.corpus, manifest) if not args.skip_projects else []
        units = None
        if repo["language"] == "delphi" and not args.skip_units:
            base = os.path.normpath(os.path.join(args.corpus, repo["name"]))
            info, declared = units_inventory(base)
            subjects = sorted(path for _, path in files if path in info)
            units = (base, info, declared, units_plan(info, subjects), [p for p in subjects if not info[p]["fits"]])
        inventory[repo["name"]] = {
            "singleFiles": len(files),
            "projects": [{"name": p["name"], "files": len(p["files"])} for p in projects],
            "unitsBatches": len(units[3]) if units else 0,
        }
        for target in targets:
            for rel, path in files:
                tasks.append(("single", repo, rel, path, target))
            for project in projects:
                tasks.append(("project", repo, project, None, target))
            if units:
                for batch in units[3]:
                    tasks.append(("units", repo, (units[0], units[1], units[2], batch), None, target))
                for path in units[4]:
                    records.append(units_oversized(repo, units[0], units[1], path, target))
    print(f"{len(tasks)} tareas", file=sys.stderr)
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        futures = []
        for kind, repo, unit, path, target in tasks:
            if kind == "single":
                futures.append(pool.submit(single_task, repo, unit, path, target, timeout, repo["language"]))
            elif kind == "units":
                futures.append(pool.submit(units_task, repo, *unit, target, max(timeout, 60), workdir))
            else:
                futures.append(pool.submit(project_task, repo, unit, target, max(timeout, 60), repo["language"], workdir))
        for index, future in enumerate(concurrent.futures.as_completed(futures), 1):
            result = future.result()
            records.extend(result if isinstance(result, list) else [result])
            if index % 500 == 0:
                print(f"{index}/{len(futures)}", file=sys.stderr)
        paths = {(repo["name"], unit): (repo, path) for kind, repo, unit, path, target in tasks if kind == "single"}
        oversized = [r for r in records if r["mode"] == "single" and r["status"] == "limit_exceeded"]
        print(f"{len(oversized)} tareas recortadas a los límites", file=sys.stderr)
        probes = []
        for r in oversized:
            repo, path = paths[(r["repo"], r["unit"])]
            probes.append(pool.submit(single_task, repo, r["unit"], path, r["target"], timeout, repo["language"], "truncated"))
        for future in concurrent.futures.as_completed(probes):
            records.append(future.result())
    records.sort(key=lambda r: (r["repo"], r["mode"], r["unit"], r["target"]))
    engine_version = subprocess.run([ENGINE, "version"], capture_output=True, text=True).stdout.strip()
    summary = aggregate(records, sources, manifest, reference)
    meta = {
        "engineVersion": engine_version,
        "engineBuilt": os.environ.get("L2M_ENGINE_BUILT", "desconocido"),
        "startedAt": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(started)),
        "elapsedSeconds": int(time.time() - started),
        "targets": targets,
        "reference": reference,
        "timeoutSeconds": timeout,
        "inventory": inventory,
        "repos": [{**{k: r.get(k) for k in ("name", "repo", "url", "commit", "license", "language", "nivel")}, "tier": tier_of(r)} for r in manifest["repos"]],
    }
    for r in records:
        r.pop("warningMessages", None)
    document = {"meta": meta, "summary": summary, "records": records}
    out = os.path.join(workdir, "result")
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "corpus.json"), "w", encoding="utf-8") as handle:
        json.dump(document, handle, ensure_ascii=False, indent=1)
    with open(os.path.join(out, "corpus-report.md"), "w", encoding="utf-8") as handle:
        handle.write(render_report(summary, meta))
    if args.tar:
        buffer = io.BytesIO()
        with tarfile.open(fileobj=buffer, mode="w") as tar:
            for name in ("corpus.json", "corpus-report.md"):
                tar.add(os.path.join(out, name), arcname=name)
        sys.stdout.buffer.write(buffer.getvalue())
    else:
        print(out)
    shutil.rmtree(os.path.join(workdir, "in"), ignore_errors=True)


def units_rows(document):
    reference = document["meta"]["reference"]
    tiers = {repo["name"]: repo["tier"] for repo in document["meta"]["repos"]}
    return {
        (r["repo"], r["unit"]): r
        for r in document["records"]
        if r["mode"] == UNITS_MODE and r["target"] == reference
    }, tiers


def command_compare(args):
    before, tiers = units_rows(json.load(open(args.before)))
    after, _ = units_rows(json.load(open(args.after)))
    keys = sorted(set(before) & set(after))
    groups = collections.defaultdict(list)
    for key in keys:
        groups[key[0]].append(key)
        groups["*" + tiers[key[0]]].append(key)
        groups["total"].append(key)
    result = {}
    for name, members in groups.items():
        ok = [k for k in members if before[k]["status"] == "ok" and after[k]["status"] == "ok"]
        old = units_figures([(before[k], None) for k in ok])
        new = units_figures([(after[k], None) for k in ok])
        entry = {
            "files": len(members),
            "comparable": len(ok),
            "excludedBySize": sum(1 for k in members if after[k]["status"] == "limit_exceeded"),
            "failedBefore": sum(1 for k in members if before[k]["status"] not in ("ok", "limit_exceeded")),
            "failedAfter": sum(1 for k in members if after[k]["status"] not in ("ok", "limit_exceeded")),
            "recovered": sum(1 for k in members if before[k]["status"] not in ("ok", "limit_exceeded") and after[k]["status"] == "ok"),
            "regressed": sum(1 for k in members if before[k]["status"] == "ok" and after[k]["status"] != "ok"),
            "before": {key: old[key] for key in ("statements", "translated", "coverage", "migrableStatements", "migrableTranslated", "migrableCoverage", "crossUnitWarnings")},
            "after": {key: new[key] for key in ("statements", "translated", "coverage", "migrableStatements", "migrableTranslated", "migrableCoverage", "crossUnitWarnings")},
        }
        for key in ("coverage", "migrableCoverage"):
            if entry["before"][key] is not None and entry["after"][key] is not None:
                entry["after"][key + "Points"] = round(100 * (entry["after"][key] - entry["before"][key]), 2)
        result[name] = entry
    if args.json:
        json.dump(result, open(args.json, "w"), ensure_ascii=False, indent=1)
    rows = []
    for name, e in sorted(result.items(), key=lambda item: (item[0].startswith("total"), item[0].startswith("*"), item[0])):
        rows.append([
            name, e["files"], e["excludedBySize"], e["failedBefore"], e["failedAfter"], e["recovered"], e["regressed"], e["comparable"],
            as_pct2(e["before"]["migrableCoverage"]), as_pct2(e["after"]["migrableCoverage"]),
            as_pct2(e["before"]["coverage"]), as_pct2(e["after"]["coverage"]),
            e["before"]["crossUnitWarnings"], e["after"]["crossUnitWarnings"],
        ])
    print(md_table(["repo", "archivos", "excluidos por tamaño", "fallidos antes", "fallidos ahora", "recuperados", "regresiones", "comparables", "migrable antes", "migrable ahora", "total antes", "total ahora", "avisos antes", "avisos ahora"], rows))


def same_failure(kind, signature, record):
    if record["status"] != kind:
        return False
    if kind == "panic" and signature:
        return record.get("panicAt") == signature
    return True


EXEC_RX = re.compile(r"(?<![\w-])EXEC(?:UTE)?\s+(CICS|DLI)\b(.*?)(?<![\w-])END-EXEC\b", re.S | re.I)
EXEC_TWO_WORDS = {"HANDLE", "SEND", "RECEIVE", "IGNORE", "PUSH", "POP", "GET"}


def exec_verb(body):
    words = re.findall(r"[A-Z][\w-]*", body.upper())
    if not words:
        return "?"
    return " ".join(words[:2]) if words[0] in EXEC_TWO_WORDS and len(words) > 1 else words[0]


def command_exec(args):
    manifest = json.load(open(args.manifest))
    rows = []
    verbs = {}
    for repo in manifest["repos"]:
        if repo["language"] != "cobol" or (args.only and repo["name"] not in args.only.split(",")):
            continue
        base = os.path.join(args.corpus, repo["name"])
        exts = set(manifest["extensions"]["cobol"])
        row = {"repo": repo["name"], "files": 0, "filesCics": 0, "cics": 0, "filesDli": 0, "dli": 0}
        counter = {"CICS": collections.Counter(), "DLI": collections.Counter()}
        for path in walk(base) if os.path.isdir(base) else []:
            if extension(path) not in exts:
                continue
            row["files"] += 1
            text, _ = decode(open(path, "rb").read())
            found = collections.Counter()
            for match in EXEC_RX.finditer("\n".join(clean_cobol(text))):
                kind = match.group(1).upper()
                found[kind] += 1
                counter[kind][exec_verb(match.group(2))] += 1
            for kind, key in (("CICS", "cics"), ("DLI", "dli")):
                if found[kind]:
                    row["files" + kind.capitalize()] += 1
                    row[key] += found[kind]
        rows.append(row)
        verbs[repo["name"]] = {kind: dict(c.most_common()) for kind, c in counter.items() if c}
    print(md_table(["Repo", "Archivos COBOL", "Con CICS", "EXEC CICS", "Con DLI", "EXEC DLI"],
                   [[r["repo"], r["files"], r["filesCics"], r["cics"], r["filesDli"], r["dli"]] for r in rows]))
    print()
    print(json.dumps(verbs, indent=1, ensure_ascii=False))


def command_reduce(args):
    raw = open(args.file, "rb").read()
    text, _ = decode(raw)
    lines = text.split("\n")
    budget_end = time.monotonic() + args.budget

    def check(candidate):
        data = "\n".join(candidate).encode("utf-8")
        cmd = [ENGINE, "translate", "--from", args.source, "--to", args.target, "--report", "--file-name", "repro.txt"]
        returncode, stdout, stderr, timed_out, elapsed = run_engine(cmd, data, args.timeout)
        status, detail = classify(returncode, stdout, stderr, timed_out)
        detail["status"] = status
        return same_failure(args.kind, args.signature, detail)

    if not check(lines):
        print("la entrada original no reproduce el fallo", file=sys.stderr)
        sys.exit(1)
    granularity = 2
    while len(lines) >= 2 and time.monotonic() < budget_end:
        chunk = max(1, len(lines) // granularity)
        reduced = False
        for start in range(0, len(lines), chunk):
            if time.monotonic() >= budget_end:
                break
            candidate = lines[:start] + lines[start + chunk:]
            if candidate and check(candidate):
                lines = candidate
                granularity = max(granularity - 1, 2)
                reduced = True
                break
        if not reduced:
            if chunk == 1:
                break
            granularity = min(len(lines), granularity * 2)
    sys.stdout.write("\n".join(lines))
    print(f"\n{len(text.split(chr(10)))} -> {len(lines)} líneas", file=sys.stderr)


def main():
    parser = argparse.ArgumentParser()
    sub = parser.add_subparsers(dest="command", required=True)
    fetch = sub.add_parser("fetch-list")
    fetch.add_argument("--manifest", required=True)
    fetch.add_argument("--only", default="")
    run = sub.add_parser("run")
    run.add_argument("--manifest", required=True)
    run.add_argument("--corpus", required=True)
    run.add_argument("--workdir", default="/tmp/l2m-corpus")
    run.add_argument("--targets", default="")
    run.add_argument("--timeout", type=int, default=0)
    run.add_argument("--jobs", type=int, default=2)
    run.add_argument("--only", default="")
    run.add_argument("--skip-projects", action="store_true")
    run.add_argument("--skip-units", action="store_true")
    run.add_argument("--tar", action="store_true")
    compare = sub.add_parser("compare")
    compare.add_argument("before")
    compare.add_argument("after")
    compare.add_argument("--json", default="")
    exec_count = sub.add_parser("exec")
    exec_count.add_argument("--manifest", required=True)
    exec_count.add_argument("--corpus", required=True)
    exec_count.add_argument("--only", default="")
    reduce = sub.add_parser("reduce")
    reduce.add_argument("--file", required=True)
    reduce.add_argument("--source", required=True)
    reduce.add_argument("--target", required=True)
    reduce.add_argument("--kind", required=True, choices=["panic", "timeout"])
    reduce.add_argument("--signature", default="")
    reduce.add_argument("--timeout", type=int, default=20)
    reduce.add_argument("--budget", type=int, default=600)
    args = parser.parse_args()
    {"fetch-list": command_fetch_list, "run": command_run, "compare": command_compare, "exec": command_exec, "reduce": command_reduce}[args.command](args)


if __name__ == "__main__":
    main()
