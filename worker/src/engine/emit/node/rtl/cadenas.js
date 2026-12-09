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
