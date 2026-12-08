pub(super) const FILE_HELPERS: &str = "const cobFiles = new Map();

function filePath(assigned) {
  const path = String(assigned).trim();
  if (!path.includes(\"/\") && !path.includes(\"\\\\\")) {
    const key = path.replace(/[^A-Za-z0-9_]/g, \"_\");
    for (const variable of [`DD_${key}`, `dd_${key}`]) {
      const value = process.env[variable];
      if (value) {
        return value;
      }
    }
  }
  return path;
}

function fileStatus(name, status, strict) {
  if (strict && status[0] >= \"1\") {
    const reasons = {
      \"10\": \"end of file\",
      \"35\": \"file does not exist\",
      \"37\": \"permission denied\",
      \"41\": \"file already open\",
      \"42\": \"file not open\",
      \"46\": \"read after end of file\",
      \"47\": \"input denied\",
      \"48\": \"output denied\",
    };
    process.stderr.write(`libcob: error: ${reasons[status] ?? \"permanent error\"} (status = ${status}) for file ${name}\\n`);
    process.exit(1);
  }
  return status;
}

function fileOpen(name, assigned, mode, optional, strict) {
  if (cobFiles.has(name)) {
    return fileStatus(name, \"41\", strict);
  }
  const path = filePath(assigned);
  const exists = nodeFs.existsSync(path);
  try {
    if (mode === \"I\") {
      if (!exists) {
        if (!optional) {
          return fileStatus(name, \"35\", strict);
        }
        cobFiles.set(name, { mode, lines: [], next: 0, rest: null, record: \"\", ended: false });
        return \"05\";
      }
      const lines = nodeFs.readFileSync(path, \"utf8\").split(\"\\n\");
      if (lines[lines.length - 1] === \"\") {
        lines.pop();
      }
      cobFiles.set(name, { mode, lines, next: 0, rest: null, record: \"\", ended: false });
      return \"00\";
    }
    let status = \"00\";
    if (mode === \"E\" && !exists) {
      if (!optional) {
        return fileStatus(name, \"35\", strict);
      }
      status = \"05\";
    }
    const fd = nodeFs.openSync(path, mode === \"E\" ? \"a\" : \"w\");
    cobFiles.set(name, { mode, fd, pending: false });
    return status;
  } catch (error) {
    const denied = [\"EACCES\", \"EPERM\", \"EISDIR\"].includes(error.code);
    return fileStatus(name, denied ? \"37\" : \"30\", strict);
  }
}

function fileClose(name, strict) {
  const file = cobFiles.get(name);
  if (!file) {
    return fileStatus(name, \"42\", strict);
  }
  cobFiles.delete(name);
  try {
    if (file.fd !== undefined) {
      if (file.pending) {
        nodeFs.writeSync(file.fd, \"\\n\");
      }
      nodeFs.closeSync(file.fd);
    }
  } catch {
    return fileStatus(name, \"30\", strict);
  }
  return \"00\";
}

function fileRead(name, width, strict, atEnd) {
  const file = cobFiles.get(name);
  if (!file || file.mode !== \"I\") {
    return fileStatus(name, \"47\", strict);
  }
  if (file.ended) {
    return fileStatus(name, \"46\", strict);
  }
  let line = file.rest;
  file.rest = null;
  if (line === null) {
    if (file.next >= file.lines.length) {
      file.ended = true;
      return atEnd ? \"10\" : fileStatus(name, \"10\", strict);
    }
    line = file.lines[file.next++];
    if (line.endsWith(\"\\r\")) {
      line = line.slice(0, -1);
    }
  }
  let status = \"00\";
  if (line.length > width) {
    file.rest = line.slice(width);
    line = line.slice(0, width);
    status = \"06\";
  }
  file.record = line.padEnd(width);
  return status;
}

function fileRecord(name) {
  return cobFiles.get(name)?.record ?? \"\";
}

function fileWrite(name, text, when, lines, strict) {
  const file = cobFiles.get(name);
  if (!file || file.fd === undefined) {
    return fileStatus(name, \"48\", strict);
  }
  const advance = lines < 0 ? \"\\f\" : lines === 0 ? \"\\r\" : \"\\n\".repeat(lines);
  const data = text.replace(/ +$/, \"\");
  const before = when === 1 ? advance : \"\";
  const after = when === 2 ? advance : when === 0 ? \"\\n\" : \"\";
  file.pending = when === 1;
  try {
    nodeFs.writeSync(file.fd, before + data + after);
  } catch {
    return fileStatus(name, \"30\", strict);
  }
  return \"00\";
}";

pub(super) const RECORD_HELPERS: &str = "function recNum(text) {
  let digits = \"0\";
  let negative = false;
  for (let at = 0; at < text.length; at++) {
    const ch = text[at];
    const code = text.charCodeAt(at);
    const last = at === text.length - 1;
    if (ch >= \"0\" && ch <= \"9\") {
      digits += ch;
    } else if (last && ch >= \"p\" && ch <= \"y\") {
      digits += String.fromCharCode(code - 64);
      negative = true;
    } else if (last && ch >= \"J\" && ch <= \"R\") {
      digits += String.fromCharCode(code - 25);
      negative = true;
    } else if (last && ch >= \"A\" && ch <= \"I\") {
      digits += String.fromCharCode(code - 16);
    } else {
      digits += \"0\";
      negative = negative || (last && ch === \"}\");
    }
  }
  const value = BigInt(digits);
  return negative ? -value : value;
}

function recDigits(value, width, signed) {
  let text = (value < 0n ? -value : value).toString().padStart(width, \"0\").slice(-width);
  if (signed && value < 0n) {
    text = text.slice(0, -1) + String.fromCharCode(text.charCodeAt(width - 1) + 64);
  }
  return text;
}";
