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
