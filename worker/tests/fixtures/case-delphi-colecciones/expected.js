import { pathToFileURL } from "node:url";

const logger = console;

let li = null;
let ls = null;
let lf = null;
let o = null;
let d = null;
let grupos = null;
let l64 = null;
let dd = null;
let dk = null;
let fila = new Array(3).fill(null);
let hojas = [];
let it = null;
let i = 0;
let v = 0;
let s = "";
let t = "";
let coleccion = null;
let posicion = 0;
let coleccion2 = null;
let posicion2 = 0;
let coleccion3 = null;
let posicion3 = 0;
let posicion4 = 0;
let elemento = null;
let posicion5 = 0;
let posicion6 = 0;
let elemento2 = null;
let posicion7 = 0;
let elemento3 = null;
let liberados = null;
let posicion8 = 0;
let elemento4 = null;
let coleccion4 = null;
let posicion9 = 0;
let liberados2 = null;
let posicion10 = 0;
let elemento5 = null;
let posicion11 = 0;
let elemento6 = null;
let liberados3 = null;
let posicion12 = 0;
let elemento7 = null;
let liberados4 = null;
let posicion13 = 0;
let elemento8 = null;
let liberados5 = null;
let posicion14 = 0;
let elemento9 = null;
let encontrado = false;
let encontrado2 = false;

class Item {
  constructor() {
    this.n = 0;
  }

  create(an) {
    this.n = an;
    return this;
  }

  destroy() {
    logger.info(`free ${this.n}`);
  }
}

export function suma(lista) {
  let result = 0;
  let v2 = 0;
  let coleccion5 = null;
  let posicion15 = 0;
  result = 0;
  coleccion5 = lista;
  posicion15 = 0;
  while (posicion15 < coleccion5.count()) {
    v2 = coleccion5.get(posicion15);
    posicion15++;
    result += v2;
  }
  return result;
}

export function volcar(tabla) {
  let p = null;
  let orden = null;
  let coleccion5 = null;
  let posicion15 = 0;
  orden = new RtlCadenas();
  coleccion5 = tabla;
  posicion15 = 0;
  while (posicion15 < coleccion5.count()) {
    p = coleccion5.pairAt(posicion15);
    posicion15++;
    orden.add(`${p.key()}=${p.value()}`);
  }
  orden.sort();
  logger.info(`${tabla.count()} ${orden.commaText()}`);
}

function resizeItemArray(source, length) {
  let result = [];
  let count = 0;
  let position = 0;
  result = new Array(length).fill(null);
  count = source.length;
  if (count > length) {
    count = length;
  }
  for (position = 0; position <= count - 1; position++) {
    result[position] = source[position];
  }
  return result;
}

export function main() {
  li = new RtlLista();
  li.add(5);
  li.add(3);
  logger.info(li.add(9));
  li.insert(0, 7);
  li.insert(4, 1);
  s = "";
  coleccion = li;
  posicion = 0;
  while (posicion < coleccion.count()) {
    i = coleccion.get(posicion);
    posicion++;
    s = `${s}${i} `;
  }
  logger.info(s);
  li.sort();
  s = "";
  coleccion2 = li;
  posicion2 = 0;
  while (posicion2 < coleccion2.count()) {
    i = coleccion2.get(posicion2);
    posicion2++;
    s = `${s}${i} `;
  }
  logger.info(`${s}${li.count()} ${suma(li)}`);
  logger.info(`${li.indexOf(9)} ${li.indexOf(4)} ${String(li.contains(3)).toUpperCase()} ${li.remove(5)} ${li.remove(42)}`);
  li.exchange(0, 1);
  li.delete(0);
  li.set(0, 11);
  li.set(1, li.get(1) + 100);
  logger.info(`${li.get(0)} ${li.get(1)} ${li.count()}`);
  li.clear();
  logger.info(li.count());
  ls = new RtlLista();
  ls.add("b");
  ls.add("B");
  ls.add("a");
  ls.add("_");
  ls.sort();
  s = "";
  coleccion3 = ls;
  posicion3 = 0;
  while (posicion3 < coleccion3.count()) {
    t = coleccion3.get(posicion3);
    posicion3++;
    s = `${s}${t} `;
  }
  logger.info(`${s}${ls.indexOf("A")} ${ls.indexOf("a")}`);
  lf = new RtlLista();
  lf.add(2.5);
  lf.add(-1.25);
  lf.sort();
  logger.info(`${lf.get(0).toFixed(2)} ${lf.get(1).toFixed(2)}`);
  o = new RtlLista(true);
  o.add(new Item().create(1));
  o.add(new Item().create(2));
  o.add(new Item().create(3));
  o.add(new Item().create(4));
  logger.info("delete");
  posicion4 = 0;
  if (o.owns()) {
    elemento = o.get(posicion4);
    o.delete(posicion4);
    if (elemento !== null) {
      elemento.destroy();
    }
  } else {
    o.delete(posicion4);
  }
  logger.info("remove");
  it = o.get(0);
  posicion5 = o.indexOf(it);
  if (posicion5 >= 0) {
    posicion6 = posicion5;
    if (o.owns()) {
      elemento2 = o.get(posicion6);
      o.delete(posicion6);
      if (elemento2 !== null) {
        elemento2.destroy();
      }
    } else {
      o.delete(posicion6);
    }
  }
  logger.info("set");
  posicion7 = 0;
  elemento3 = o.get(posicion7);
  o.set(posicion7, new Item().create(5));
  if (o.owns()) {
    if (elemento3 !== null) {
      elemento3.destroy();
    }
  }
  logger.info("exchange");
  o.exchange(0, 1);
  logger.info(`${o.get(0).n}${o.get(1).n}${o.count()}${String(o.owns()).toUpperCase()}`);
  logger.info("clear");
  if (o.owns()) {
    liberados = new RtlLista();
    posicion8 = 0;
    while (posicion8 < o.count()) {
      liberados.add(o.get(posicion8));
      posicion8++;
    }
    o.clear();
    posicion8 = 0;
    while (posicion8 < liberados.count()) {
      elemento4 = liberados.get(posicion8);
      if (elemento4 !== null) {
        elemento4.destroy();
      }
      posicion8++;
    }
  } else {
    o.clear();
  }
  o.add(new Item().create(6));
  o.add(new Item().create(7));
  s = "";
  coleccion4 = o;
  posicion9 = 0;
  while (posicion9 < coleccion4.count()) {
    it = coleccion4.get(posicion9);
    posicion9++;
    s = `${s}${it.n} `;
  }
  logger.info(s);
  logger.info("free");
  if (o !== null) {
    if (o.owns()) {
      liberados2 = new RtlLista();
      posicion10 = 0;
      while (posicion10 < o.count()) {
        liberados2.add(o.get(posicion10));
        posicion10++;
      }
      o.clear();
      posicion10 = 0;
      while (posicion10 < liberados2.count()) {
        elemento5 = liberados2.get(posicion10);
        if (elemento5 !== null) {
          elemento5.destroy();
        }
        posicion10++;
      }
    }
  }
  o = new RtlLista(false);
  it = new Item().create(8);
  o.add(it);
  posicion11 = 0;
  if (o.owns()) {
    elemento6 = o.get(posicion11);
    o.delete(posicion11);
    if (elemento6 !== null) {
      elemento6.destroy();
    }
  } else {
    o.delete(posicion11);
  }
  if (o !== null) {
    if (o.owns()) {
      liberados3 = new RtlLista();
      posicion12 = 0;
      while (posicion12 < o.count()) {
        liberados3.add(o.get(posicion12));
        posicion12++;
      }
      o.clear();
      posicion12 = 0;
      while (posicion12 < liberados3.count()) {
        elemento7 = liberados3.get(posicion12);
        if (elemento7 !== null) {
          elemento7.destroy();
        }
        posicion12++;
      }
    }
  }
  logger.info(`noowns ${it.n}`);
  if (it !== null) {
    it.destroy();
  }
  o = new RtlLista(true);
  o.setOwns(false);
  o.add(new Item().create(9));
  if (o.owns()) {
    liberados4 = new RtlLista();
    posicion13 = 0;
    while (posicion13 < o.count()) {
      liberados4.add(o.get(posicion13));
      posicion13++;
    }
    o.clear();
    posicion13 = 0;
    while (posicion13 < liberados4.count()) {
      elemento8 = liberados4.get(posicion13);
      if (elemento8 !== null) {
        elemento8.destroy();
      }
      posicion13++;
    }
  } else {
    o.clear();
  }
  o.setOwns(true);
  o.add(new Item().create(10));
  if (o !== null) {
    if (o.owns()) {
      liberados5 = new RtlLista();
      posicion14 = 0;
      while (posicion14 < o.count()) {
        liberados5.add(o.get(posicion14));
        posicion14++;
      }
      o.clear();
      posicion14 = 0;
      while (posicion14 < liberados5.count()) {
        elemento9 = liberados5.get(posicion14);
        if (elemento9 !== null) {
          elemento9.destroy();
        }
        posicion14++;
      }
    }
  }
  d = new RtlDiccionario();
  d.add("uno", 1);
  d.add("dos", 2);
  d.addOrSet("uno", 11);
  d.addOrSet("tres", 3);
  logger.info(`${d.count()} ${d.get("uno")} ${d.get("dos")} ${String(d.containsKey("dos")).toUpperCase()}${String(d.containsKey("DOS")).toUpperCase()}`);
  d.set("dos", 22);
  d.set("uno", 12);
  logger.info(d.get("dos"));
  v = 99;
  encontrado = d.containsKey("zz");
  if (encontrado) {
    v = d.get("zz");
  } else {
    v = 0;
  }
  if (encontrado) {
    logger.info(`zz ${v}`);
  } else {
    logger.info(`sin zz ${v}`);
  }
  encontrado2 = d.containsKey("tres");
  if (encontrado2) {
    v = d.get("tres");
  } else {
    v = 0;
  }
  if (encontrado2) {
    logger.info(`tres ${v}`);
  }
  volcar(d);
  d.remove("tres");
  d.remove("nada");
  volcar(d);
  d.clear();
  logger.info(d.count());
  l64 = new RtlLista();
  i = 7;
  l64.add(i);
  l64.add(1);
  l64.add(2);
  l64.set(0, i + 1);
  l64.set(2, 3);
  logger.info(`${l64.get(0)} ${l64.indexOf(1)} ${String(l64.contains(3)).toUpperCase()} ${l64.remove(1)} ${l64.count()}`);
  lf = new RtlLista();
  lf.add(i);
  lf.add(1);
  lf.insert(0, 2);
  lf.set(1, i + 1);
  logger.info(`${lf.get(0).toFixed(1)} ${lf.get(1).toFixed(1)} ${lf.indexOf(1)} ${String(lf.contains(2)).toUpperCase()}`);
  dd = new RtlDiccionario();
  dd.add("a", 0);
  dd.set("a", i);
  dd.addOrSet("b", 2);
  logger.info(`${dd.get("a").toFixed(1)} ${dd.get("b").toFixed(1)} ${dd.count()}`);
  dk = new RtlDiccionario();
  dk.add(1, "uno");
  dk.addOrSet(i, "siete");
  dk.set(1, "UNO");
  logger.info(`${dk.get(1)} ${String(dk.containsKey(i)).toUpperCase()} ${String(dk.containsKey(2)).toUpperCase()} ${dk.count()}`);
  dk.remove(1);
  logger.info(dk.count());
  for (i = 1; i <= 3; i++) {
    fila[i - 1] = new RtlLista();
    fila[i - 1].add(i * 10);
  }
  logger.info(fila[0].get(0) + fila[1].get(0) + fila[2].get(0));
  for (i = 1; i <= 3; i++) {
  }
  hojas = resizeItemArray(hojas, 2);
  hojas[0] = new RtlDiccionario();
  hojas[1] = new RtlDiccionario();
  hojas[0].add("x", 1);
  hojas[1].add("y", 2);
  hojas[1].set("y", 5);
  logger.info(`${hojas[0].get("x") + hojas[1].get("y")} ${hojas.length}`);
  it = new Item().create(50);
  logger.info("TItem");
  if (it !== null) {
    it.destroy();
  }
  grupos = new RtlDiccionario();
  for (i = 1; i <= 6; i++) {
    if (!grupos.containsKey(i % 2)) {
      grupos.add(i % 2, new RtlLista());
    }
    grupos.get(i % 2).add(i);
  }
  logger.info(`${suma(grupos.get(0))} ${suma(grupos.get(1))} ${grupos.get(1).count()}`);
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

class RtlLista {
  constructor(owns = false) {
    this.items = [];
    this.ownsItems = owns;
  }

  check(index, limit) {
    if (index < 0 || index >= limit) {
      throw rtlFallo("EArgumentOutOfRangeException", "Argument out of range");
    }
  }

  count() {
    return this.items.length;
  }

  get(index) {
    this.check(index, this.items.length);
    return this.items[index];
  }

  set(index, value) {
    this.check(index, this.items.length);
    this.items[index] = value;
  }

  add(value) {
    this.items.push(value);
    return this.items.length - 1;
  }

  insert(index, value) {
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
    return this.items.indexOf(value);
  }

  contains(value) {
    return this.items.includes(value);
  }

  remove(value) {
    const at = this.items.indexOf(value);
    if (at >= 0) {
      this.items.splice(at, 1);
    }
    return at;
  }

  exchange(first, second) {
    this.check(first, this.items.length);
    this.check(second, this.items.length);
    const held = this.items[first];
    this.items[first] = this.items[second];
    this.items[second] = held;
  }

  sort() {
    this.items.sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
  }

  owns() {
    return this.ownsItems;
  }

  setOwns(value) {
    this.ownsItems = value;
  }
}

class RtlPar {
  constructor(key, value) {
    this.k = key;
    this.v = value;
  }

  key() {
    return this.k;
  }

  value() {
    return this.v;
  }
}

class RtlDiccionario {
  constructor() {
    this.map = new Map();
    this.snapshot = undefined;
  }

  static failure(message) {
    return rtlFallo("EListError", message);
  }

  count() {
    return this.map.size;
  }

  get(key) {
    if (!this.map.has(key)) {
      throw RtlDiccionario.failure("Dictionary key does not exist");
    }
    return this.map.get(key);
  }

  set(key, value) {
    if (!this.map.has(key)) {
      throw RtlDiccionario.failure("Item not found");
    }
    this.map.set(key, value);
  }

  add(key, value) {
    if (this.map.has(key)) {
      throw RtlDiccionario.failure("Duplicates not allowed in dictionary");
    }
    this.map.set(key, value);
    this.snapshot = undefined;
  }

  addOrSet(key, value) {
    this.map.set(key, value);
    this.snapshot = undefined;
  }

  remove(key) {
    this.map.delete(key);
    this.snapshot = undefined;
  }

  containsKey(key) {
    return this.map.has(key);
  }

  clear() {
    this.map.clear();
    this.snapshot = undefined;
  }

  pairAt(index) {
    if (this.snapshot === undefined) {
      this.snapshot = [...this.map.keys()];
    }
    const key = this.snapshot[index];
    return new RtlPar(key, this.map.get(key));
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main();
}
