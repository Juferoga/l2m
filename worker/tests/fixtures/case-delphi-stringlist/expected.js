import { pathToFileURL } from "node:url";

const logger = console;

let l = null;
let m = null;
let s = "";
let i = 0;
let n = 0;
let ob = null;
let otro = null;

export function mostrar(titulo, lista) {
  let i2 = 0;
  let s2 = "";
  s2 = `${titulo} ${lista.count()}:`;
  for (i2 = 0; i2 <= lista.count() - 1; i2++) {
    s2 = `${s2} [${lista.get(i2)}]`;
  }
  logger.info(s2);
}

export function ver(sender) {
  logger.info(`sender ${String(sender !== null).toUpperCase()}`);
}

export function unir(lista) {
  let result = "";
  let s2 = "";
  let coleccion = null;
  let posicion = 0;
  result = "";
  coleccion = lista;
  posicion = 0;
  while (posicion < coleccion.count()) {
    s2 = coleccion.get(posicion);
    posicion++;
    result = `${result}${s2};`;
  }
  return result;
}

export function main() {
  l = new RtlCadenas();
  try {
    l.add("b");
    l.add("A");
    l.add("a b");
    l.add("");
    l.add("x\"y");
    l.add("c,d");
    l.add(" lead");
    logger.info(l.commaText());
    l.setDelimiter(";");
    logger.info(l.delimitedText());
    logger.info(`${l.indexOf("a")} ${l.indexOf("B")} ${l.indexOf("zz")}`);
    l.sort();
    logger.info(l.commaText());
    l.clear();
    l.setCommaText("uno, dos \"tres cuatro\",cinco,,\"a\"\"b\" , seis");
    mostrar("comma", l);
    l.setText("l1\r\nl2\nl3\rl4\n");
    mostrar("text", l);
    l.setText("x\n\n");
    logger.info(l.count());
    l.clear();
    l.add("k=v");
    l.add("Nom=Val");
    l.add("sinigual");
    l.add("k2=v=2");
    logger.info(`${l.name(0)}|${l.name(1)}|${l.name(2)}|${l.name(3)}`);
    logger.info(`${l.value("K")}|${l.value("nom")}|${l.value("zz")}|${l.value("k2")}`);
    logger.info(`${l.valueFromIndex(0)}|${l.valueFromIndex(2)}|${l.valueFromIndex(3)}`);
    l.setValue("k", "nuevo");
    l.setValue("otro", "o");
    logger.info(l.commaText());
    l.setValueFromIndex(0, "vfi");
    logger.info(l.commaText());
    l.clear();
    l.setSorted(true);
    l.setDuplicates(0);
    l.add("m");
    l.add("B");
    l.add("a");
    logger.info(`${l.add("b")} ${l.add("M")}`);
    logger.info(l.commaText());
    l.setDuplicates(1);
    l.add("c");
    logger.info(`${l.commaText()} ${String(l.sorted()).toUpperCase()}`);
    l.setSorted(false);
    l.insert(0, "zz");
    l.exchange(0, 1);
    logger.info(l.commaText());
    l.setSorted(true);
    logger.info(`${l.commaText()} ${l.indexOf("ZZ")}`);
    logger.info(unir(l));
    l.clear();
    l.setSorted(true);
    l.setDuplicates(1);
    l.add("b");
    l.add("a");
    l.add("B");
    l.add("A");
    l.add("a");
    logger.info(l.commaText());
    l.setSorted(false);
    l.clear();
    l.add("x");
    l.add("y");
    l.delete(0);
    logger.info(`${l.get(0)}${l.get(0)}${l.count()}`);
    l.set(0, "w");
    l.set(0, `${l.get(0)}!`);
    logger.info(`[${l.text()}]`);
    l.clear();
    l.add("");
    logger.info(`[${l.commaText()}]`);
    l.clear();
    logger.info(`[${l.commaText()}][${l.text()}]`);
    l.setCommaText("a,");
    logger.info(l.count());
    l.setDelimiter("|");
    l.setDelimitedText("p|q r|\"s|t\"");
    logger.info(`${l.count()} ${l.get(2)} ${l.delimiter()}`);
    m = new RtlCadenas();
    m.setText(l.text());
    m.add("extra");
    logger.info(`${m.count()} ${l.count()} TStringList`);
    n = 0;
    for (i = 0; i <= m.count() - 1; i++) {
      if (m.get(i).indexOf("e") + 1 > 0) {
        n++;
      }
    }
    logger.info(n);
    m = null;
    logger.info(String(m !== null).toUpperCase());
    ob = new Object();
    otro = new Object();
    logger.info(`${String(ob === otro).toUpperCase()} ${String(ob === ob).toUpperCase()} ${String(ob !== null).toUpperCase()}`);
    otro = null;
    logger.info(String(otro !== null).toUpperCase());
    ver(l);
    ob = l;
    logger.info(String(ob !== null).toUpperCase());
    l.add("u");
    if (l.duplicates() === 1) {
      logger.info("acepta");
    } else {
      logger.info("no acepta");
    }
    if (l.count() !== 5) {
      throw new Error("Assertion failed: cuenta");
    }
    s = l.get(0);
    logger.info(s);
  } finally {
  }
}

function rtlFallo(clase, mensaje) {
  return new Error(clase + ": " + mensaje);
}

class RtlCadenas {
  constructor() {
    this.items = [];
    this.isSorted = false;
    this.dups = 0;
    this.sep = ",";
  }

  static failure(message) {
    return rtlFallo("EStringListError", message);
  }

  check(index, limit) {
    if (index < 0 || index >= limit) {
      throw RtlCadenas.failure("List index (" + index + ") out of bounds");
    }
  }

  static compare(left, right) {
    const a = left.replace(/[A-Z]/g, (c) => c.toLowerCase());
    const b = right.replace(/[A-Z]/g, (c) => c.toLowerCase());
    return a < b ? -1 : a > b ? 1 : 0;
  }

  find(value) {
    let low = 0;
    let high = this.items.length - 1;
    let found = false;
    while (low <= high) {
      const middle = low + Math.floor((high - low) / 2);
      const result = RtlCadenas.compare(this.items[middle], value);
      if (result < 0) {
        low = middle + 1;
      } else {
        high = middle - 1;
        if (result === 0) {
          found = true;
          if (this.dups !== 1) {
            low = middle;
          }
        }
      }
    }
    return found ? low : -1 - low;
  }

  count() {
    return this.items.length;
  }

  get(index) {
    this.check(index, this.items.length);
    return this.items[index];
  }

  set(index, value) {
    if (this.isSorted) {
      throw RtlCadenas.failure("Operation not allowed on sorted list");
    }
    this.check(index, this.items.length);
    this.items[index] = value;
  }

  add(value) {
    if (!this.isSorted) {
      this.items.push(value);
      return this.items.length - 1;
    }
    const found = this.find(value);
    if (found >= 0 && this.dups === 0) {
      return found;
    }
    if (found >= 0 && this.dups === 2) {
      throw RtlCadenas.failure("String list does not allow duplicates");
    }
    const at = found >= 0 ? found : -1 - found;
    this.items.splice(at, 0, value);
    return at;
  }

  insert(index, value) {
    if (this.isSorted) {
      throw RtlCadenas.failure("Operation not allowed on sorted list");
    }
    this.check(index, this.items.length + 1);
    this.items.splice(index, 0, value);
  }

  delete(index) {
    this.check(index, this.items.length);
    this.items.splice(index, 1);
  }

  clear() {
    this.items = [];
  }

  indexOf(value) {
    if (this.isSorted) {
      const found = this.find(value);
      return found >= 0 ? found : -1;
    }
    return this.items.findIndex((item) => RtlCadenas.compare(item, value) === 0);
  }

  exchange(first, second) {
    this.check(first, this.items.length);
    this.check(second, this.items.length);
    const held = this.items[first];
    this.items[first] = this.items[second];
    this.items[second] = held;
  }

  sort() {
    this.items.sort(RtlCadenas.compare);
  }

  text() {
    return this.items.map((item) => item + "\n").join("");
  }

  setText(value) {
    this.items = [];
    const lines = value.split(/\r\n|\r|\n/);
    if (lines[lines.length - 1] === "") {
      lines.pop();
    }
    for (const line of lines) {
      this.add(line);
    }
  }

  joined(separator) {
    if (this.items.length === 1 && this.items[0] === "") {
      return '""';
    }
    return this.items
      .map((item) => {
        const quoted = [...item].some((c) => c <= " " || c === '"' || c === separator);
        return quoted ? '"' + item.replaceAll('"', '""') + '"' : item;
      })
      .join(separator);
  }

  split(value, separator) {
    this.items = [];
    const length = value.length;
    let at = 0;
    let first = true;
    while (at < length) {
      if (!first && value[at] === separator) {
        at++;
      }
      while (at < length && value[at] <= " ") {
        at++;
      }
      if (at < length) {
        if (value[at] === '"') {
          let item = "";
          let end = at + 1;
          while (end < length && (value[end] !== '"' || (end + 1 < length && value[end + 1] === '"'))) {
            if (value[end] === '"') {
              end++;
            }
            item += value[end];
            end++;
          }
          this.add(item);
          at = end + 1;
        } else {
          let end = at;
          while (end < length && value[end] > " " && value[end] !== separator) {
            end++;
          }
          this.add(value.substring(at, end));
          at = end;
        }
      } else if (!first) {
        this.add("");
      }
      while (at < length && value[at] <= " ") {
        at++;
      }
      first = false;
    }
  }

  commaText() {
    return this.joined(",");
  }

  setCommaText(value) {
    this.split(value, ",");
  }

  delimitedText() {
    return this.joined(this.sep);
  }

  setDelimitedText(value) {
    this.split(value, this.sep);
  }

  delimiter() {
    return this.sep;
  }

  setDelimiter(value) {
    this.sep = value === "" ? "\0" : value[0];
  }

  name(index) {
    const item = this.get(index);
    const at = item.indexOf("=");
    return at < 0 ? "" : item.substring(0, at);
  }

  indexOfName(key) {
    return this.items.findIndex((item) => {
      const at = item.indexOf("=");
      return at >= 0 && RtlCadenas.compare(item.substring(0, at), key) === 0;
    });
  }

  value(key) {
    const at = this.indexOfName(key);
    return at < 0 ? "" : this.items[at].substring(this.items[at].indexOf("=") + 1);
  }

  setValue(key, value) {
    const at = this.indexOfName(key);
    if (at < 0) {
      this.add(key + "=" + value);
    } else {
      this.set(at, key + "=" + value);
    }
  }

  valueFromIndex(index) {
    const item = this.get(index);
    const at = item.indexOf("=");
    return at < 0 ? item : item.substring(at + 1);
  }

  setValueFromIndex(index, value) {
    this.set(index, this.name(index) + "=" + value);
  }

  sorted() {
    return this.isSorted;
  }

  setSorted(value) {
    if (value && !this.isSorted) {
      this.sort();
    }
    this.isSorted = value;
  }

  duplicates() {
    return this.dups;
  }

  setDuplicates(value) {
    this.dups = value;
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
