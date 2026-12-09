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
