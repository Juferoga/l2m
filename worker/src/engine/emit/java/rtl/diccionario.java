static final class RtlPar<K, V> {
    private final K key;
    private final V value;

    RtlPar(K key, V value) {
        this.key = key;
        this.value = value;
    }

    K key() {
        return key;
    }

    V value() {
        return value;
    }
}

static final class RtlDiccionario<K, V> {
    private final java.util.HashMap<K, V> map = new java.util.HashMap<>();
    private final java.util.ArrayList<K> keys = new java.util.ArrayList<>();

    private static RuntimeException failure(String message) {
        return RtlFallo.crear.apply("EListError", message);
    }

    int count() {
        return keys.size();
    }

    V get(K key) {
        if (!map.containsKey(key)) {
            throw failure("Dictionary key does not exist");
        }
        return map.get(key);
    }

    void set(K key, V value) {
        if (!map.containsKey(key)) {
            throw failure("Item not found");
        }
        map.put(key, value);
    }

    void add(K key, V value) {
        if (map.containsKey(key)) {
            throw failure("Duplicates not allowed in dictionary");
        }
        map.put(key, value);
        keys.add(key);
    }

    void addOrSet(K key, V value) {
        if (!map.containsKey(key)) {
            keys.add(key);
        }
        map.put(key, value);
    }

    void remove(K key) {
        if (map.containsKey(key)) {
            map.remove(key);
            keys.remove(key);
        }
    }

    boolean containsKey(K key) {
        return map.containsKey(key);
    }

    void clear() {
        map.clear();
        keys.clear();
    }

    RtlPar<K, V> pairAt(int index) {
        K key = keys.get(index);
        return new RtlPar<>(key, map.get(key));
    }
}
