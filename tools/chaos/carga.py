import argparse
import io
import zipfile
import json
import threading
import time
import urllib.error
import urllib.request
import uuid
from concurrent.futures import ThreadPoolExecutor


def cobol(index, blocks):
    lines = [
        "       IDENTIFICATION DIVISION.",
        f"       PROGRAM-ID. CAOS{index:04d}.",
        "       DATA DIVISION.",
        "       WORKING-STORAGE SECTION.",
        "       01  WS-A            PIC S9(7) VALUE 10.",
        "       01  WS-B            PIC 9(5) VALUE 3.",
        "       01  WS-COUNT        PIC 9(5) VALUE 0.",
        "       PROCEDURE DIVISION.",
        "       MAIN-PARA.",
    ]
    for block in range(blocks):
        lines += [
            f"           IF WS-A > {block} AND WS-B < {block + index % 7}",
            f"               ADD {block} TO WS-COUNT",
            "           ELSE",
            "               SUBTRACT 1 FROM WS-COUNT",
            "           END-IF",
            "           EVALUATE TRUE",
            f"               WHEN WS-COUNT > {block * 3}",
            f"                   DISPLAY \"CAOS {index} BLOQUE {block}\"",
            "               WHEN OTHER",
            "                   CONTINUE",
            "           END-EVALUATE",
        ]
    lines += ["           STOP RUN."]
    return "\n".join(lines) + "\n"


def project_zip(index, run, programs, blocks):
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", zipfile.ZIP_DEFLATED) as archive:
        calls = []
        for number in range(programs):
            name = f"P{index:03d}{number:03d}"[:8]
            code = cobol(index * 1000 + number, blocks).replace(f"CAOS{(index * 1000 + number):04d}", name, 1)
            code = code.replace("           STOP RUN.", "           GOBACK.")
            archive.writestr(f"{name}.cbl", code)
            calls.append(f"           CALL \"{name}\"")
        main = "\n".join([
            "       IDENTIFICATION DIVISION.",
            f"       PROGRAM-ID. M{run[:6].upper()}.",
            "       PROCEDURE DIVISION.",
            *calls,
            "           STOP RUN.",
        ]) + "\n"
        archive.writestr("PRINCIPAL.cbl", main)
    return buffer.getvalue()


def multipart(fields, files=None):
    boundary = "l2m" + uuid.uuid4().hex
    body = b""
    for name, value in fields.items():
        body += (f"--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n").encode()
    for name, (file_name, data) in (files or {}).items():
        body += (f"--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{file_name}\"\r\n"
                 "Content-Type: application/zip\r\n\r\n").encode() + data + b"\r\n"
    body += f"--{boundary}--\r\n".encode()
    return body, f"multipart/form-data; boundary={boundary}"


def payload(api, index, run, projects_every, blocks, programs):
    if projects_every and index % projects_every == 0:
        body, content_type = multipart({
            "sourceLanguage": "cobol",
            "targetLanguage": ["java", "python", "go", "node", "rust"][index % 5],
            "projectName": f"caos-{run}-{index}",
        }, {"file": (f"caos-{index}.zip", project_zip(index, run, programs, blocks // 3))})
        return f"{api}/api/projects", body, content_type
    data = {
        "sourceLanguage": "cobol",
        "targetLanguage": ["java", "python", "go", "node", "rust"][index % 5],
        "code": cobol(index, blocks).replace("CAOS", f"C{run[:3]}"[:4], 1),
        "fileName": f"CAOS{index:04d}.cbl",
    }
    return f"{api}/api/migrations", json.dumps(data).encode(), "application/json"


def request(url, body, content_type, key):
    return urllib.request.Request(url, data=body, method="POST",
                                  headers={"Content-Type": content_type, "Idempotency-Key": key})


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--api", default="http://127.0.0.1:38080")
    parser.add_argument("--total", type=int, default=200)
    parser.add_argument("--concurrency", type=int, default=12)
    parser.add_argument("--projects-every", type=int, default=5)
    parser.add_argument("--blocks", type=int, default=90)
    parser.add_argument("--programs", type=int, default=25)
    parser.add_argument("--accepted", required=True)
    parser.add_argument("--stats", required=True)
    parser.add_argument("--deadline", type=float, default=240)
    args = parser.parse_args()
    run = uuid.uuid4().hex[:8]
    lock = threading.Lock()
    stats = {"accepted": 0, "replayed": 0, "inProgress": 0, "keyReused": 0, "errors": 0, "retries": 0, "giveUp": 0,
             "latenciesMs": []}
    started = time.time()
    out = open(args.accepted, "w")

    def submit(index):
        delay = 0.2
        key = f"caos-{run}-{index}"
        url, body, content_type = payload(args.api, index, run, args.projects_every, args.blocks, args.programs)
        while time.time() - started < args.deadline:
            begin = time.time()
            try:
                with urllib.request.urlopen(request(url, body, content_type, key), timeout=15) as response:
                    data = json.loads(response.read())
                    if response.status == 202:
                        with lock:
                            stats["accepted"] += 1
                            if response.headers.get("Idempotent-Replayed") == "true":
                                stats["replayed"] += 1
                            stats["latenciesMs"].append(round((time.time() - begin) * 1000, 1))
                            out.write(f"{data['id']}\n")
                            out.flush()
                        return
            except urllib.error.HTTPError as error:
                with lock:
                    stats["errors"] += 1
                    stats["retries"] += 1
                    stats.setdefault("lastError", f"{error.code} {error.reason}")
                    if error.code == 409:
                        stats["inProgress"] += 1
                    if error.code == 422:
                        stats["keyReused"] += 1
                        return
            except (urllib.error.URLError, ConnectionError, TimeoutError, OSError) as error:
                with lock:
                    stats["errors"] += 1
                    stats["retries"] += 1
                    stats.setdefault("lastError", str(error))
            time.sleep(delay)
            delay = min(delay * 2, 3)
        with lock:
            stats["giveUp"] += 1

    with ThreadPoolExecutor(max_workers=args.concurrency) as pool:
        list(pool.map(submit, range(args.total)))
    out.close()
    latencies = sorted(stats.pop("latenciesMs"))
    if latencies:
        stats["p50Ms"] = latencies[len(latencies) // 2]
        stats["p95Ms"] = latencies[int(len(latencies) * 0.95) - 1]
    stats["seconds"] = round(time.time() - started, 1)
    with open(args.stats, "w") as handle:
        json.dump(stats, handle, indent=2)
    print(json.dumps(stats))


if __name__ == "__main__":
    main()
