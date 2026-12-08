package app.migrated;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Cadenas implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Cadenas.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private RtlCadenas l;
        private RtlCadenas m;
        private String s = "";
        private int i;
        private int n;
        private Object ob;
        private Object otro;

        void run(String... args) {
            l = new RtlCadenas();
            try {
                l.add("b");
                l.add("A");
                l.add("a b");
                l.add("");
                l.add("x\"y");
                l.add("c,d");
                l.add(" lead");
                logger.info("{}", l.commaText());
                l.setDelimiter(";");
                logger.info("{}", l.delimitedText());
                logger.info("{} {} {}", l.indexOf("a"), l.indexOf("B"), l.indexOf("zz"));
                l.sort();
                logger.info("{}", l.commaText());
                l.clear();
                l.setCommaText("uno, dos \"tres cuatro\",cinco,,\"a\"\"b\" , seis");
                mostrar("comma", l);
                l.setText("l1\r\nl2\nl3\rl4\n");
                mostrar("text", l);
                l.setText("x\n\n");
                logger.info("{}", l.count());
                l.clear();
                l.add("k=v");
                l.add("Nom" + "=" + "Val");
                l.add("sinigual");
                l.add("k2=v=2");
                logger.info("{}|{}|{}|{}", l.name(0), l.name(1), l.name(2), l.name(3));
                logger.info("{}|{}|{}|{}", l.value("K"), l.value("nom"), l.value("zz"), l.value("k2"));
                logger.info("{}|{}|{}", l.valueFromIndex(0), l.valueFromIndex(2), l.valueFromIndex(3));
                l.setValue("k", "nuevo");
                l.setValue("otro", "o");
                logger.info("{}", l.commaText());
                l.setValueFromIndex(0, "vfi");
                logger.info("{}", l.commaText());
                l.clear();
                l.setSorted(true);
                l.setDuplicates(0);
                l.add("m");
                l.add("B");
                l.add("a");
                logger.info("{} {}", l.add("b"), l.add("M"));
                logger.info("{}", l.commaText());
                l.setDuplicates(1);
                l.add("c");
                logger.info("{} {}", l.commaText(), String.valueOf(l.sorted()).toUpperCase());
                l.setSorted(false);
                l.insert(0, "zz");
                l.exchange(0, 1);
                logger.info("{}", l.commaText());
                l.setSorted(true);
                logger.info("{} {}", l.commaText(), l.indexOf("ZZ"));
                logger.info("{}", unir(l));
                l.clear();
                l.setSorted(true);
                l.setDuplicates(1);
                l.add("b");
                l.add("a");
                l.add("B");
                l.add("A");
                l.add("a");
                logger.info("{}", l.commaText());
                l.setSorted(false);
                l.clear();
                l.add("x");
                l.add("y");
                l.delete(0);
                logger.info("{}{}{}", l.get(0), l.get(0), l.count());
                l.set(0, "w");
                l.set(0, l.get(0) + "!");
                logger.info("[{}]", l.text());
                l.clear();
                l.add("");
                logger.info("[{}]", l.commaText());
                l.clear();
                logger.info("[{}][{}]", l.commaText(), l.text());
                l.setCommaText("a,");
                logger.info("{}", l.count());
                l.setDelimiter("|");
                l.setDelimitedText("p|q r|\"s|t\"");
                logger.info("{} {} {}", l.count(), l.get(2), l.delimiter());
                m = new RtlCadenas();
                m.setText(l.text());
                m.add("extra");
                logger.info("{} {} TStringList", m.count(), l.count());
                n = 0;
                for (i = 0; i <= m.count() - 1; i++) {
                    if (m.get(i).indexOf("e") + 1 > 0) {
                        n++;
                    }
                }
                logger.info("{}", n);
                m = null;
                logger.info("{}", String.valueOf(m != null).toUpperCase());
                ob = new Object();
                otro = new Object();
                logger.info("{} {} {}", String.valueOf(ob == otro).toUpperCase(), String.valueOf(ob == ob).toUpperCase(), String.valueOf(ob != null).toUpperCase());
                otro = null;
                logger.info("{}", String.valueOf(otro != null).toUpperCase());
                ver(l);
                ob = l;
                logger.info("{}", String.valueOf(ob != null).toUpperCase());
                l.add("u");
                if (l.duplicates() == 1) {
                    logger.info("acepta");
                } else {
                    logger.info("no acepta");
                }
                if (l.count() != 5) {
                    throw new UnsupportedOperationException("Assertion failed: cuenta");
                }
                s = l.get(0);
                logger.info("{}", s);
            } finally {
            }
        }

        public void mostrar(String titulo, RtlCadenas lista) {
            int i2 = 0;
            String s2 = "";
            s2 = titulo + " " + String.valueOf(lista.count()) + ":";
            for (i2 = 0; i2 <= lista.count() - 1; i2++) {
                s2 = s2 + " [" + lista.get(i2) + "]";
            }
            logger.info("{}", s2);
        }

        public void ver(Object sender) {
            logger.info("sender {}", String.valueOf(sender != null).toUpperCase());
        }

        public String unir(RtlCadenas lista) {
            String result = "";
            String s2 = "";
            RtlCadenas coleccion = null;
            int posicion = 0;
            result = "";
            coleccion = lista;
            posicion = 0;
            while (posicion < coleccion.count()) {
                s2 = coleccion.get(posicion);
                posicion++;
                result = result + s2 + ";";
            }
            return result;
        }

        RuntimeException rtlFallo(String clase, String mensaje) {
            return new IllegalStateException(clase + ": " + mensaje);
        }

        final class RtlCadenas {
            private final java.util.ArrayList<String> items = new java.util.ArrayList<>();
            private boolean sorted;
            private int duplicates;
            private String delimiter = ",";

            private RuntimeException failure(String message) {
                return rtlFallo("EStringListError", message);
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
    }
}
