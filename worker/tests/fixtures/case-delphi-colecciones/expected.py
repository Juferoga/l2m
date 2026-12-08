import logging

logger = logging.getLogger(__name__)

li = None
ls = None
lf = None
o = None
d = None
grupos = None
l64 = None
dd = None
dk = None
fila = [None] * 3
hojas = []
it = None
i = 0
v = 0
s = ""
t = ""
coleccion = None
posicion = 0
coleccion2 = None
posicion2 = 0
coleccion3 = None
posicion3 = 0
posicion4 = 0
elemento = None
posicion5 = 0
posicion6 = 0
elemento2 = None
posicion7 = 0
elemento3 = None
liberados = None
posicion8 = 0
elemento4 = None
coleccion4 = None
posicion9 = 0
liberados2 = None
posicion10 = 0
elemento5 = None
posicion11 = 0
elemento6 = None
liberados3 = None
posicion12 = 0
elemento7 = None
liberados4 = None
posicion13 = 0
elemento8 = None
liberados5 = None
posicion14 = 0
elemento9 = None
encontrado = False
encontrado2 = False


class Item:
    def __init__(self):
        self.n = 0

    def create(self, an: int) -> "Item":
        self.n = an
        return self

    def destroy(self):
        logger.info("free %s", self.n)


def suma(lista: "RtlLista") -> int:
    result = 0
    v2 = 0
    coleccion5 = None
    posicion15 = 0
    result = 0
    coleccion5 = lista
    posicion15 = 0
    while posicion15 < coleccion5.count():
        v2 = coleccion5.get(posicion15)
        posicion15 += 1
        result += v2
    return result


def volcar(tabla: "RtlDiccionario"):
    p = None
    orden = None
    coleccion5 = None
    posicion15 = 0
    orden = RtlCadenas()
    coleccion5 = tabla
    posicion15 = 0
    while posicion15 < coleccion5.count():
        p = coleccion5.pair_at(posicion15)
        posicion15 += 1
        orden.add(f"{p.key()}={p.value()}")
    orden.sort()
    logger.info("%s %s", tabla.count(), orden.comma_text())


def resize_item_array(source: list["RtlDiccionario"], length: int) -> list["RtlDiccionario"]:
    result = []
    count = 0
    position = 0
    result = [None] * length
    count = len(source)
    if count > length:
        count = length
    for position in range(0, count):
        result[position] = source[position]
    return result


def main():
    global li, ls, lf, o, d, grupos, l64, dd, dk, fila, hojas, it, i, v, s, t, coleccion, posicion, coleccion2, posicion2, coleccion3, posicion3, posicion4, elemento, posicion5, posicion6, elemento2, posicion7, elemento3, liberados, posicion8, elemento4, coleccion4, posicion9, liberados2, posicion10, elemento5, posicion11, elemento6, liberados3, posicion12, elemento7, liberados4, posicion13, elemento8, liberados5, posicion14, elemento9, encontrado, encontrado2
    li = RtlLista()
    li.add(5)
    li.add(3)
    logger.info("%s", li.add(9))
    li.insert(0, 7)
    li.insert(4, 1)
    s = ""
    coleccion = li
    posicion = 0
    while posicion < coleccion.count():
        i = coleccion.get(posicion)
        posicion += 1
        s = f"{s}{i} "
    logger.info("%s", s)
    li.sort()
    s = ""
    coleccion2 = li
    posicion2 = 0
    while posicion2 < coleccion2.count():
        i = coleccion2.get(posicion2)
        posicion2 += 1
        s = f"{s}{i} "
    logger.info("%s%s %s", s, li.count(), suma(li))
    logger.info("%s %s %s %s %s", li.index_of(9), li.index_of(4), str(li.contains(3)).upper(), li.remove(5), li.remove(42))
    li.exchange(0, 1)
    li.delete(0)
    li.set(0, 11)
    li.set(1, li.get(1) + 100)
    logger.info("%s %s %s", li.get(0), li.get(1), li.count())
    li.clear()
    logger.info("%s", li.count())
    ls = RtlLista()
    ls.add("b")
    ls.add("B")
    ls.add("a")
    ls.add("_")
    ls.sort()
    s = ""
    coleccion3 = ls
    posicion3 = 0
    while posicion3 < coleccion3.count():
        t = coleccion3.get(posicion3)
        posicion3 += 1
        s = f"{s}{t} "
    logger.info("%s%s %s", s, ls.index_of("A"), ls.index_of("a"))
    lf = RtlLista()
    lf.add(2.5)
    lf.add(-1.25)
    lf.sort()
    logger.info("%.2f %.2f", lf.get(0), lf.get(1))
    o = RtlLista(True)
    o.add(Item().create(1))
    o.add(Item().create(2))
    o.add(Item().create(3))
    o.add(Item().create(4))
    logger.info("delete")
    posicion4 = 0
    if o.owns():
        elemento = o.get(posicion4)
        o.delete(posicion4)
        if elemento is not None:
            elemento.destroy()
    else:
        o.delete(posicion4)
    logger.info("remove")
    it = o.get(0)
    posicion5 = o.index_of(it)
    if posicion5 >= 0:
        posicion6 = posicion5
        if o.owns():
            elemento2 = o.get(posicion6)
            o.delete(posicion6)
            if elemento2 is not None:
                elemento2.destroy()
        else:
            o.delete(posicion6)
    logger.info("set")
    posicion7 = 0
    elemento3 = o.get(posicion7)
    o.set(posicion7, Item().create(5))
    if o.owns():
        if elemento3 is not None:
            elemento3.destroy()
    logger.info("exchange")
    o.exchange(0, 1)
    logger.info("%s%s%s%s", o.get(0).n, o.get(1).n, o.count(), str(o.owns()).upper())
    logger.info("clear")
    if o.owns():
        liberados = RtlLista()
        posicion8 = 0
        while posicion8 < o.count():
            liberados.add(o.get(posicion8))
            posicion8 += 1
        o.clear()
        posicion8 = 0
        while posicion8 < liberados.count():
            elemento4 = liberados.get(posicion8)
            if elemento4 is not None:
                elemento4.destroy()
            posicion8 += 1
    else:
        o.clear()
    o.add(Item().create(6))
    o.add(Item().create(7))
    s = ""
    coleccion4 = o
    posicion9 = 0
    while posicion9 < coleccion4.count():
        it = coleccion4.get(posicion9)
        posicion9 += 1
        s = f"{s}{it.n} "
    logger.info("%s", s)
    logger.info("free")
    if o is not None:
        if o.owns():
            liberados2 = RtlLista()
            posicion10 = 0
            while posicion10 < o.count():
                liberados2.add(o.get(posicion10))
                posicion10 += 1
            o.clear()
            posicion10 = 0
            while posicion10 < liberados2.count():
                elemento5 = liberados2.get(posicion10)
                if elemento5 is not None:
                    elemento5.destroy()
                posicion10 += 1
    o = RtlLista(False)
    it = Item().create(8)
    o.add(it)
    posicion11 = 0
    if o.owns():
        elemento6 = o.get(posicion11)
        o.delete(posicion11)
        if elemento6 is not None:
            elemento6.destroy()
    else:
        o.delete(posicion11)
    if o is not None:
        if o.owns():
            liberados3 = RtlLista()
            posicion12 = 0
            while posicion12 < o.count():
                liberados3.add(o.get(posicion12))
                posicion12 += 1
            o.clear()
            posicion12 = 0
            while posicion12 < liberados3.count():
                elemento7 = liberados3.get(posicion12)
                if elemento7 is not None:
                    elemento7.destroy()
                posicion12 += 1
    logger.info("noowns %s", it.n)
    if it is not None:
        it.destroy()
    o = RtlLista(True)
    o.set_owns(False)
    o.add(Item().create(9))
    if o.owns():
        liberados4 = RtlLista()
        posicion13 = 0
        while posicion13 < o.count():
            liberados4.add(o.get(posicion13))
            posicion13 += 1
        o.clear()
        posicion13 = 0
        while posicion13 < liberados4.count():
            elemento8 = liberados4.get(posicion13)
            if elemento8 is not None:
                elemento8.destroy()
            posicion13 += 1
    else:
        o.clear()
    o.set_owns(True)
    o.add(Item().create(10))
    if o is not None:
        if o.owns():
            liberados5 = RtlLista()
            posicion14 = 0
            while posicion14 < o.count():
                liberados5.add(o.get(posicion14))
                posicion14 += 1
            o.clear()
            posicion14 = 0
            while posicion14 < liberados5.count():
                elemento9 = liberados5.get(posicion14)
                if elemento9 is not None:
                    elemento9.destroy()
                posicion14 += 1
    d = RtlDiccionario()
    d.add("uno", 1)
    d.add("dos", 2)
    d.add_or_set("uno", 11)
    d.add_or_set("tres", 3)
    logger.info("%s %s %s %s%s", d.count(), d.get("uno"), d.get("dos"), str(d.contains_key("dos")).upper(), str(d.contains_key("DOS")).upper())
    d.set("dos", 22)
    d.set("uno", 12)
    logger.info("%s", d.get("dos"))
    v = 99
    encontrado = d.contains_key("zz")
    if encontrado:
        v = d.get("zz")
    else:
        v = 0
    if encontrado:
        logger.info("zz %s", v)
    else:
        logger.info("sin zz %s", v)
    encontrado2 = d.contains_key("tres")
    if encontrado2:
        v = d.get("tres")
    else:
        v = 0
    if encontrado2:
        logger.info("tres %s", v)
    volcar(d)
    d.remove("tres")
    d.remove("nada")
    volcar(d)
    d.clear()
    logger.info("%s", d.count())
    l64 = RtlLista()
    i = 7
    l64.add(i)
    l64.add(1)
    l64.add(2)
    l64.set(0, i + 1)
    l64.set(2, 3)
    logger.info("%s %s %s %s %s", l64.get(0), l64.index_of(1), str(l64.contains(3)).upper(), l64.remove(1), l64.count())
    lf = RtlLista()
    lf.add(i)
    lf.add(1)
    lf.insert(0, 2)
    lf.set(1, i + 1)
    logger.info("%.1f %.1f %s %s", lf.get(0), lf.get(1), lf.index_of(1), str(lf.contains(2)).upper())
    dd = RtlDiccionario()
    dd.add("a", 0)
    dd.set("a", i)
    dd.add_or_set("b", 2)
    logger.info("%.1f %.1f %s", dd.get("a"), dd.get("b"), dd.count())
    dk = RtlDiccionario()
    dk.add(1, "uno")
    dk.add_or_set(i, "siete")
    dk.set(1, "UNO")
    logger.info("%s %s %s %s", dk.get(1), str(dk.contains_key(i)).upper(), str(dk.contains_key(2)).upper(), dk.count())
    dk.remove(1)
    logger.info("%s", dk.count())
    for i in range(1, 4):
        fila[i - 1] = RtlLista()
        fila[i - 1].add(i * 10)
    logger.info("%s", fila[0].get(0) + fila[1].get(0) + fila[2].get(0))
    for i in range(1, 4):
        pass
    hojas = resize_item_array(hojas, 2)
    hojas[0] = RtlDiccionario()
    hojas[1] = RtlDiccionario()
    hojas[0].add("x", 1)
    hojas[1].add("y", 2)
    hojas[1].set("y", 5)
    logger.info("%s %s", hojas[0].get("x") + hojas[1].get("y"), len(hojas))
    it = Item().create(50)
    logger.info("TItem")
    if it is not None:
        it.destroy()
    grupos = RtlDiccionario()
    for i in range(1, 7):
        if not grupos.contains_key(_rtl_mod(i, 2)):
            grupos.add(_rtl_mod(i, 2), RtlLista())
        grupos.get(_rtl_mod(i, 2)).add(i)
    logger.info("%s %s %s", suma(grupos.get(0)), suma(grupos.get(1)), grupos.get(1).count())


def _rtl_div(left, right):
    quotient = abs(left) // abs(right)
    return quotient if (left < 0) == (right < 0) else -quotient


def _rtl_mod(left, right):
    return left - right * _rtl_div(left, right)


def rtl_fallo(clase, mensaje):
    return RuntimeError(clase + ": " + mensaje)


class RtlCadenas:
    def __init__(self):
        self.items = []
        self.is_sorted = False
        self.dups = 0
        self.sep = ","

    @staticmethod
    def failure(message):
        return rtl_fallo("EStringListError", message)

    def check(self, index, limit):
        if index < 0 or index >= limit:
            raise RtlCadenas.failure(f"List index ({index}) out of bounds")

    @staticmethod
    def lowered(text):
        return "".join(chr(ord(c) + 32) if "A" <= c <= "Z" else c for c in text)

    @staticmethod
    def compare(left, right):
        a = RtlCadenas.lowered(left)
        b = RtlCadenas.lowered(right)
        return -1 if a < b else 1 if a > b else 0

    def find(self, value):
        low = 0
        high = len(self.items) - 1
        found = False
        while low <= high:
            middle = low + (high - low) // 2
            result = RtlCadenas.compare(self.items[middle], value)
            if result < 0:
                low = middle + 1
            else:
                high = middle - 1
                if result == 0:
                    found = True
                    if self.dups != 1:
                        low = middle
        return low if found else -1 - low

    def count(self):
        return len(self.items)

    def get(self, index):
        self.check(index, len(self.items))
        return self.items[index]

    def set(self, index, value):
        if self.is_sorted:
            raise RtlCadenas.failure("Operation not allowed on sorted list")
        self.check(index, len(self.items))
        self.items[index] = value

    def add(self, value):
        if not self.is_sorted:
            self.items.append(value)
            return len(self.items) - 1
        found = self.find(value)
        if found >= 0 and self.dups == 0:
            return found
        if found >= 0 and self.dups == 2:
            raise RtlCadenas.failure("String list does not allow duplicates")
        at = found if found >= 0 else -1 - found
        self.items.insert(at, value)
        return at

    def insert(self, index, value):
        if self.is_sorted:
            raise RtlCadenas.failure("Operation not allowed on sorted list")
        self.check(index, len(self.items) + 1)
        self.items.insert(index, value)

    def delete(self, index):
        self.check(index, len(self.items))
        del self.items[index]

    def clear(self):
        self.items = []

    def index_of(self, value):
        if self.is_sorted:
            found = self.find(value)
            return found if found >= 0 else -1
        for at, item in enumerate(self.items):
            if RtlCadenas.compare(item, value) == 0:
                return at
        return -1

    def exchange(self, first, second):
        self.check(first, len(self.items))
        self.check(second, len(self.items))
        self.items[first], self.items[second] = self.items[second], self.items[first]

    def sort(self):
        self.items.sort(key=RtlCadenas.lowered)

    def text(self):
        return "".join(item + "\n" for item in self.items)

    def set_text(self, value):
        self.items = []
        lines = value.replace("\r\n", "\n").replace("\r", "\n").split("\n")
        if lines[-1] == "":
            lines.pop()
        for line in lines:
            self.add(line)

    def joined(self, separator):
        if len(self.items) == 1 and self.items[0] == "":
            return '""'
        out = []
        for item in self.items:
            if any(c <= " " or c == '"' or c == separator for c in item):
                out.append('"' + item.replace('"', '""') + '"')
            else:
                out.append(item)
        return separator.join(out)

    def split(self, value, separator):
        self.items = []
        length = len(value)
        at = 0
        first = True
        while at < length:
            if not first and value[at] == separator:
                at += 1
            while at < length and value[at] <= " ":
                at += 1
            if at < length:
                if value[at] == '"':
                    item = []
                    end = at + 1
                    while end < length and (value[end] != '"' or (end + 1 < length and value[end + 1] == '"')):
                        if value[end] == '"':
                            end += 1
                        item.append(value[end])
                        end += 1
                    self.add("".join(item))
                    at = end + 1
                else:
                    end = at
                    while end < length and value[end] > " " and value[end] != separator:
                        end += 1
                    self.add(value[at:end])
                    at = end
            elif not first:
                self.add("")
            while at < length and value[at] <= " ":
                at += 1
            first = False

    def comma_text(self):
        return self.joined(",")

    def set_comma_text(self, value):
        self.split(value, ",")

    def delimited_text(self):
        return self.joined(self.sep)

    def set_delimited_text(self, value):
        self.split(value, self.sep)

    def delimiter(self):
        return self.sep

    def set_delimiter(self, value):
        self.sep = value[0] if value else "\0"

    def name(self, index):
        item = self.get(index)
        at = item.find("=")
        return "" if at < 0 else item[:at]

    def index_of_name(self, key):
        for at, item in enumerate(self.items):
            equal = item.find("=")
            if equal >= 0 and RtlCadenas.compare(item[:equal], key) == 0:
                return at
        return -1

    def value(self, key):
        at = self.index_of_name(key)
        return "" if at < 0 else self.items[at][self.items[at].find("=") + 1:]

    def set_value(self, key, value):
        at = self.index_of_name(key)
        if at < 0:
            self.add(key + "=" + value)
        else:
            self.set(at, key + "=" + value)

    def value_from_index(self, index):
        item = self.get(index)
        at = item.find("=")
        return item if at < 0 else item[at + 1:]

    def set_value_from_index(self, index, value):
        self.set(index, self.name(index) + "=" + value)

    def sorted(self):
        return self.is_sorted

    def set_sorted(self, value):
        if value and not self.is_sorted:
            self.sort()
        self.is_sorted = value

    def duplicates(self):
        return self.dups

    def set_duplicates(self, value):
        self.dups = value


class RtlLista:
    def __init__(self, owns=False):
        self.items = []
        self.owns_items = owns

    def check(self, index, limit):
        if index < 0 or index >= limit:
            raise rtl_fallo("EArgumentOutOfRangeException", "Argument out of range")

    def position(self, value):
        for at, item in enumerate(self.items):
            if item == value:
                return at
        return -1

    def count(self):
        return len(self.items)

    def get(self, index):
        self.check(index, len(self.items))
        return self.items[index]

    def set(self, index, value):
        self.check(index, len(self.items))
        self.items[index] = value

    def add(self, value):
        self.items.append(value)
        return len(self.items) - 1

    def insert(self, index, value):
        self.check(index, len(self.items) + 1)
        self.items.insert(index, value)

    def delete(self, index):
        self.check(index, len(self.items))
        del self.items[index]

    def clear(self):
        self.items = []

    def index_of(self, value):
        return self.position(value)

    def contains(self, value):
        return self.position(value) >= 0

    def remove(self, value):
        at = self.position(value)
        if at >= 0:
            del self.items[at]
        return at

    def exchange(self, first, second):
        self.check(first, len(self.items))
        self.check(second, len(self.items))
        self.items[first], self.items[second] = self.items[second], self.items[first]

    def sort(self):
        self.items.sort()

    def owns(self):
        return self.owns_items

    def set_owns(self, value):
        self.owns_items = value


class RtlPar:
    def __init__(self, key, value):
        self.k = key
        self.v = value

    def key(self):
        return self.k

    def value(self):
        return self.v


class RtlDiccionario:
    def __init__(self):
        self.map = {}
        self.snapshot = None

    @staticmethod
    def failure(message):
        return rtl_fallo("EListError", message)

    def count(self):
        return len(self.map)

    def get(self, key):
        if key not in self.map:
            raise RtlDiccionario.failure("Dictionary key does not exist")
        return self.map[key]

    def set(self, key, value):
        if key not in self.map:
            raise RtlDiccionario.failure("Item not found")
        self.map[key] = value

    def add(self, key, value):
        if key in self.map:
            raise RtlDiccionario.failure("Duplicates not allowed in dictionary")
        self.map[key] = value
        self.snapshot = None

    def add_or_set(self, key, value):
        if key not in self.map:
            self.snapshot = None
        self.map[key] = value

    def remove(self, key):
        if key in self.map:
            del self.map[key]
            self.snapshot = None

    def contains_key(self, key):
        return key in self.map

    def clear(self):
        self.map.clear()
        self.snapshot = None

    def pair_at(self, index):
        if self.snapshot is None:
            self.snapshot = list(self.map)
        key = self.snapshot[index]
        return RtlPar(key, self.map[key])


if __name__ == "__main__":
    logging.basicConfig(level=logging.INFO, format="%(message)s")
    main()
