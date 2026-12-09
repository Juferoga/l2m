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
