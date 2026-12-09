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
