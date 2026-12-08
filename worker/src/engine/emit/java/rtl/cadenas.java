static final class RtlCadenas {
    private final java.util.ArrayList<String> items = new java.util.ArrayList<>();
    private boolean sorted;
    private int duplicates;
    private String delimiter = ",";

    private static RuntimeException failure(String message) {
        return RtlFallo.crear.apply("EStringListError", message);
    }

    private void check(int index, int limit) {
        if (index < 0 || index >= limit) {
            throw failure("List index (" + index + ") out of bounds");
        }
    }

    private static int compare(String left, String right) {
        int size = Math.min(left.length(), right.length());
        for (int at = 0; at < size; at++) {
            int a = lower(left.charAt(at));
            int b = lower(right.charAt(at));
            if (a != b) {
                return a - b;
            }
        }
        return left.length() - right.length();
    }

    private static int lower(char value) {
        return value >= 'A' && value <= 'Z' ? value + 32 : value;
    }

    private int find(String value) {
        int low = 0;
        int high = items.size() - 1;
        int found = -1;
        while (low <= high) {
            int middle = low + (high - low) / 2;
            int result = compare(items.get(middle), value);
            if (result < 0) {
                low = middle + 1;
            } else {
                high = middle - 1;
                if (result == 0) {
                    found = middle;
                    if (duplicates != 1) {
                        low = middle;
                    }
                }
            }
        }
        return found < 0 ? -1 - low : low;
    }

    int count() {
        return items.size();
    }

    String get(int index) {
        check(index, items.size());
        return items.get(index);
    }

    void set(int index, String value) {
        if (sorted) {
            throw failure("Operation not allowed on sorted list");
        }
        check(index, items.size());
        items.set(index, value);
    }

    int add(String value) {
        if (!sorted) {
            items.add(value);
            return items.size() - 1;
        }
        int found = find(value);
        if (found >= 0 && duplicates == 0) {
            return found;
        }
        if (found >= 0 && duplicates == 2) {
            throw failure("String list does not allow duplicates");
        }
        int at = found >= 0 ? found : -1 - found;
        items.add(at, value);
        return at;
    }

    void insert(int index, String value) {
        if (sorted) {
            throw failure("Operation not allowed on sorted list");
        }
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

    int indexOf(String value) {
        if (sorted) {
            int found = find(value);
            return found >= 0 ? found : -1;
        }
        for (int at = 0; at < items.size(); at++) {
            if (compare(items.get(at), value) == 0) {
                return at;
            }
        }
        return -1;
    }

    void exchange(int first, int second) {
        check(first, items.size());
        check(second, items.size());
        String held = items.get(first);
        items.set(first, items.get(second));
        items.set(second, held);
    }

    void sort() {
        items.sort(RtlCadenas::compare);
    }

    String text() {
        StringBuilder out = new StringBuilder();
        for (String item : items) {
            out.append(item).append('\n');
        }
        return out.toString();
    }

    void setText(String value) {
        items.clear();
        int start = 0;
        int at = 0;
        while (at < value.length()) {
            char current = value.charAt(at);
            if (current == '\r' || current == '\n') {
                add(value.substring(start, at));
                if (current == '\r' && at + 1 < value.length() && value.charAt(at + 1) == '\n') {
                    at++;
                }
                start = at + 1;
            }
            at++;
        }
        if (start < value.length()) {
            add(value.substring(start));
        }
    }

    private String joined(char separator) {
        if (items.size() == 1 && items.get(0).isEmpty()) {
            return "\"\"";
        }
        StringBuilder out = new StringBuilder();
        for (int at = 0; at < items.size(); at++) {
            if (at > 0) {
                out.append(separator);
            }
            String item = items.get(at);
            boolean quoted = false;
            for (int pos = 0; pos < item.length(); pos++) {
                char current = item.charAt(pos);
                if (current <= ' ' || current == '"' || current == separator) {
                    quoted = true;
                }
            }
            if (quoted) {
                out.append('"').append(item.replace("\"", "\"\"")).append('"');
            } else {
                out.append(item);
            }
        }
        return out.toString();
    }

    private void split(String value, char separator) {
        items.clear();
        int length = value.length();
        int at = 0;
        boolean first = true;
        while (at < length) {
            if (!first && value.charAt(at) == separator) {
                at++;
            }
            while (at < length && value.charAt(at) <= ' ') {
                at++;
            }
            if (at < length) {
                if (value.charAt(at) == '"') {
                    StringBuilder item = new StringBuilder();
                    int end = at + 1;
                    while (end < length && (value.charAt(end) != '"' || (end + 1 < length && value.charAt(end + 1) == '"'))) {
                        if (value.charAt(end) == '"') {
                            end++;
                        }
                        item.append(value.charAt(end));
                        end++;
                    }
                    add(item.toString());
                    at = end + 1;
                } else {
                    int end = at;
                    while (end < length && value.charAt(end) > ' ' && value.charAt(end) != separator) {
                        end++;
                    }
                    add(value.substring(at, end));
                    at = end;
                }
            } else if (!first) {
                add("");
            }
            while (at < length && value.charAt(at) <= ' ') {
                at++;
            }
            first = false;
        }
    }

    String commaText() {
        return joined(',');
    }

    void setCommaText(String value) {
        split(value, ',');
    }

    String delimitedText() {
        return joined(delimiter.charAt(0));
    }

    void setDelimitedText(String value) {
        split(value, delimiter.charAt(0));
    }

    String delimiter() {
        return delimiter;
    }

    void setDelimiter(String value) {
        delimiter = value.isEmpty() ? "\0" : value.substring(0, 1);
    }

    String name(int index) {
        String item = get(index);
        int at = item.indexOf('=');
        return at < 0 ? "" : item.substring(0, at);
    }

    private int indexOfName(String key) {
        for (int at = 0; at < items.size(); at++) {
            String item = items.get(at);
            int equal = item.indexOf('=');
            if (equal >= 0 && compare(item.substring(0, equal), key) == 0) {
                return at;
            }
        }
        return -1;
    }

    String value(String key) {
        int at = indexOfName(key);
        return at < 0 ? "" : items.get(at).substring(items.get(at).indexOf('=') + 1);
    }

    void setValue(String key, String value) {
        int at = indexOfName(key);
        if (at < 0) {
            add(key + "=" + value);
        } else {
            set(at, key + "=" + value);
        }
    }

    String valueFromIndex(int index) {
        String item = get(index);
        int at = item.indexOf('=');
        return at < 0 ? item : item.substring(at + 1);
    }

    void setValueFromIndex(int index, String value) {
        set(index, name(index) + "=" + value);
    }

    boolean sorted() {
        return sorted;
    }

    void setSorted(boolean value) {
        if (value && !sorted) {
            sort();
        }
        sorted = value;
    }

    int duplicates() {
        return duplicates;
    }

    void setDuplicates(int value) {
        duplicates = value;
    }
}
