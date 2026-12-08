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
