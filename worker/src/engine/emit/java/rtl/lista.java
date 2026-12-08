static final class RtlLista<T> {
    private final java.util.ArrayList<T> items = new java.util.ArrayList<>();
    private boolean owns;

    RtlLista() {
        this(false);
    }

    RtlLista(boolean owns) {
        this.owns = owns;
    }

    private void check(int index, int limit) {
        if (index < 0 || index >= limit) {
            throw RtlFallo.crear.apply("EArgumentOutOfRangeException", "Argument out of range");
        }
    }

    private static boolean same(Object left, Object right) {
        if (left instanceof java.math.BigDecimal a && right instanceof java.math.BigDecimal b) {
            return a.compareTo(b) == 0;
        }
        return java.util.Objects.equals(left, right);
    }

    int count() {
        return items.size();
    }

    T get(int index) {
        check(index, items.size());
        return items.get(index);
    }

    void set(int index, T value) {
        check(index, items.size());
        items.set(index, value);
    }

    int add(T value) {
        items.add(value);
        return items.size() - 1;
    }

    void insert(int index, T value) {
        check(index, items.size() + 1);
        items.add(index, value);
    }

    void delete(int index) {
        check(index, items.size());
        items.remove(index);
    }

    void clear() {
        items.clear();
    }

    int indexOf(T value) {
        for (int at = 0; at < items.size(); at++) {
            if (same(items.get(at), value)) {
                return at;
            }
        }
        return -1;
    }

    boolean contains(T value) {
        return indexOf(value) >= 0;
    }

    int remove(T value) {
        int at = indexOf(value);
        if (at >= 0) {
            items.remove(at);
        }
        return at;
    }

    void exchange(int first, int second) {
        check(first, items.size());
        check(second, items.size());
        T held = items.get(first);
        items.set(first, items.get(second));
        items.set(second, held);
    }

    @SuppressWarnings("unchecked")
    void sort() {
        items.sort((left, right) -> ((Comparable<Object>) left).compareTo(right));
    }

    boolean owns() {
        return owns;
    }

    void setOwns(boolean value) {
        owns = value;
    }
}
