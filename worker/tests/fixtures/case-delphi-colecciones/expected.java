package app.migrated;

import java.util.Locale;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.boot.CommandLineRunner;
import org.springframework.stereotype.Component;

@Component
public class Colecciones implements CommandLineRunner {

    private static final Logger logger = LoggerFactory.getLogger(Colecciones.class);

    @Override
    public void run(String... args) {
        new Execution().run(args);
    }

    private final class Execution {

        private RtlLista<Integer> li;
        private RtlLista<String> ls;
        private RtlLista<Double> lf;
        private RtlLista<Item> o;
        private RtlDiccionario<String, Integer> d;
        private RtlDiccionario<Integer, RtlLista<Integer>> grupos;
        private RtlLista<Long> l64;
        private RtlDiccionario<String, Double> dd;
        private RtlDiccionario<Long, String> dk;
        private RtlLista<Integer>[] fila = ((RtlLista<Integer>[]) new RtlLista[3]);
        private RtlDiccionario<String, Integer>[] hojas = ((RtlDiccionario<String, Integer>[]) new RtlDiccionario[0]);
        private Item it;
        private int i;
        private int v;
        private String s = "";
        private String t = "";
        private RtlLista<Integer> coleccion;
        private int posicion;
        private RtlLista<Integer> coleccion2;
        private int posicion2;
        private RtlLista<String> coleccion3;
        private int posicion3;
        private int posicion4;
        private Item elemento;
        private int posicion5;
        private int posicion6;
        private Item elemento2;
        private int posicion7;
        private Item elemento3;
        private RtlLista<Item> liberados;
        private int posicion8;
        private Item elemento4;
        private RtlLista<Item> coleccion4;
        private int posicion9;
        private RtlLista<Item> liberados2;
        private int posicion10;
        private Item elemento5;
        private int posicion11;
        private Item elemento6;
        private RtlLista<Item> liberados3;
        private int posicion12;
        private Item elemento7;
        private RtlLista<Item> liberados4;
        private int posicion13;
        private Item elemento8;
        private RtlLista<Item> liberados5;
        private int posicion14;
        private Item elemento9;
        private boolean encontrado;
        private boolean encontrado2;

        void run(String... args) {
            li = new RtlLista<Integer>();
            li.add(5);
            li.add(3);
            logger.info("{}", li.add(9));
            li.insert(0, 7);
            li.insert(4, 1);
            s = "";
            coleccion = li;
            posicion = 0;
            while (posicion < coleccion.count()) {
                i = ((int) coleccion.get(posicion));
                posicion++;
                s = s + String.valueOf(i) + " ";
            }
            logger.info("{}", s);
            li.sort();
            s = "";
            coleccion2 = li;
            posicion2 = 0;
            while (posicion2 < coleccion2.count()) {
                i = ((int) coleccion2.get(posicion2));
                posicion2++;
                s = s + String.valueOf(i) + " ";
            }
            logger.info("{}{} {}", s, li.count(), suma(li));
            logger.info("{} {} {} {} {}", li.indexOf(9), li.indexOf(4), String.valueOf(li.contains(3)).toUpperCase(), li.remove(5), li.remove(42));
            li.exchange(0, 1);
            li.delete(0);
            li.set(0, 11);
            li.set(1, ((int) li.get(1)) + 100);
            logger.info("{} {} {}", ((int) li.get(0)), ((int) li.get(1)), li.count());
            li.clear();
            logger.info("{}", li.count());
            ls = new RtlLista<String>();
            ls.add("b");
            ls.add("B");
            ls.add("a");
            ls.add("_");
            ls.sort();
            s = "";
            coleccion3 = ls;
            posicion3 = 0;
            while (posicion3 < coleccion3.count()) {
                t = coleccion3.get(posicion3);
                posicion3++;
                s = s + t + " ";
            }
            logger.info("{}{} {}", s, ls.indexOf("A"), ls.indexOf("a"));
            lf = new RtlLista<Double>();
            lf.add(2.5);
            lf.add(-1.25);
            lf.sort();
            logger.info("{} {}", String.format(Locale.ROOT, "%.2f", ((double) lf.get(0))), String.format(Locale.ROOT, "%.2f", ((double) lf.get(1))));
            o = new RtlLista<Item>(true);
            o.add(new Item().create(1));
            o.add(new Item().create(2));
            o.add(new Item().create(3));
            o.add(new Item().create(4));
            logger.info("delete");
            posicion4 = 0;
            if (o.owns()) {
                elemento = o.get(posicion4);
                o.delete(posicion4);
                if (elemento != null) {
                    elemento.destroy();
                }
            } else {
                o.delete(posicion4);
            }
            logger.info("remove");
            it = o.get(0);
            posicion5 = o.indexOf(it);
            if (posicion5 >= 0) {
                posicion6 = posicion5;
                if (o.owns()) {
                    elemento2 = o.get(posicion6);
                    o.delete(posicion6);
                    if (elemento2 != null) {
                        elemento2.destroy();
                    }
                } else {
                    o.delete(posicion6);
                }
            }
            logger.info("set");
            posicion7 = 0;
            elemento3 = o.get(posicion7);
            o.set(posicion7, new Item().create(5));
            if (o.owns()) {
                if (elemento3 != null) {
                    elemento3.destroy();
                }
            }
            logger.info("exchange");
            o.exchange(0, 1);
            logger.info("{}{}{}{}", o.get(0).n, o.get(1).n, o.count(), String.valueOf(o.owns()).toUpperCase());
            logger.info("clear");
            if (o.owns()) {
                liberados = new RtlLista<Item>();
                posicion8 = 0;
                while (posicion8 < o.count()) {
                    liberados.add(o.get(posicion8));
                    posicion8++;
                }
                o.clear();
                posicion8 = 0;
                while (posicion8 < liberados.count()) {
                    elemento4 = liberados.get(posicion8);
                    if (elemento4 != null) {
                        elemento4.destroy();
                    }
                    posicion8++;
                }
            } else {
                o.clear();
            }
            o.add(new Item().create(6));
            o.add(new Item().create(7));
            s = "";
            coleccion4 = o;
            posicion9 = 0;
            while (posicion9 < coleccion4.count()) {
                it = coleccion4.get(posicion9);
                posicion9++;
                s = s + String.valueOf(it.n) + " ";
            }
            logger.info("{}", s);
            logger.info("free");
            if (o != null) {
                if (o.owns()) {
                    liberados2 = new RtlLista<Item>();
                    posicion10 = 0;
                    while (posicion10 < o.count()) {
                        liberados2.add(o.get(posicion10));
                        posicion10++;
                    }
                    o.clear();
                    posicion10 = 0;
                    while (posicion10 < liberados2.count()) {
                        elemento5 = liberados2.get(posicion10);
                        if (elemento5 != null) {
                            elemento5.destroy();
                        }
                        posicion10++;
                    }
                }
            }
            o = new RtlLista<Item>(false);
            it = new Item().create(8);
            o.add(it);
            posicion11 = 0;
            if (o.owns()) {
                elemento6 = o.get(posicion11);
                o.delete(posicion11);
                if (elemento6 != null) {
                    elemento6.destroy();
                }
            } else {
                o.delete(posicion11);
            }
            if (o != null) {
                if (o.owns()) {
                    liberados3 = new RtlLista<Item>();
                    posicion12 = 0;
                    while (posicion12 < o.count()) {
                        liberados3.add(o.get(posicion12));
                        posicion12++;
                    }
                    o.clear();
                    posicion12 = 0;
                    while (posicion12 < liberados3.count()) {
                        elemento7 = liberados3.get(posicion12);
                        if (elemento7 != null) {
                            elemento7.destroy();
                        }
                        posicion12++;
                    }
                }
            }
            logger.info("noowns {}", it.n);
            if (it != null) {
                it.destroy();
            }
            o = new RtlLista<Item>(true);
            o.setOwns(false);
            o.add(new Item().create(9));
            if (o.owns()) {
                liberados4 = new RtlLista<Item>();
                posicion13 = 0;
                while (posicion13 < o.count()) {
                    liberados4.add(o.get(posicion13));
                    posicion13++;
                }
                o.clear();
                posicion13 = 0;
                while (posicion13 < liberados4.count()) {
                    elemento8 = liberados4.get(posicion13);
                    if (elemento8 != null) {
                        elemento8.destroy();
                    }
                    posicion13++;
                }
            } else {
                o.clear();
            }
            o.setOwns(true);
            o.add(new Item().create(10));
            if (o != null) {
                if (o.owns()) {
                    liberados5 = new RtlLista<Item>();
                    posicion14 = 0;
                    while (posicion14 < o.count()) {
                        liberados5.add(o.get(posicion14));
                        posicion14++;
                    }
                    o.clear();
                    posicion14 = 0;
                    while (posicion14 < liberados5.count()) {
                        elemento9 = liberados5.get(posicion14);
                        if (elemento9 != null) {
                            elemento9.destroy();
                        }
                        posicion14++;
                    }
                }
            }
            d = new RtlDiccionario<String, Integer>();
            d.add("uno", 1);
            d.add("dos", 2);
            d.addOrSet("uno", 11);
            d.addOrSet("tres", 3);
            logger.info("{} {} {} {}{}", d.count(), ((int) d.get("uno")), ((int) d.get("dos")), String.valueOf(d.containsKey("dos")).toUpperCase(), String.valueOf(d.containsKey("DOS")).toUpperCase());
            d.set("dos", 22);
            d.set("uno", 12);
            logger.info("{}", ((int) d.get("dos")));
            v = 99;
            encontrado = d.containsKey("zz");
            if (encontrado) {
                v = ((int) d.get("zz"));
            } else {
                v = 0;
            }
            if (encontrado) {
                logger.info("zz {}", v);
            } else {
                logger.info("sin zz {}", v);
            }
            encontrado2 = d.containsKey("tres");
            if (encontrado2) {
                v = ((int) d.get("tres"));
            } else {
                v = 0;
            }
            if (encontrado2) {
                logger.info("tres {}", v);
            }
            volcar(d);
            d.remove("tres");
            d.remove("nada");
            volcar(d);
            d.clear();
            logger.info("{}", d.count());
            l64 = new RtlLista<Long>();
            i = 7;
            l64.add(((long) i));
            l64.add(((long) 1));
            l64.add(((long) 2));
            l64.set(0, ((long) i + 1));
            l64.set(2, ((long) 3));
            logger.info("{} {} {} {} {}", ((long) l64.get(0)), l64.indexOf(((long) 1)), String.valueOf(l64.contains(((long) 3))).toUpperCase(), l64.remove(((long) 1)), l64.count());
            lf = new RtlLista<Double>();
            lf.add(((double) i));
            lf.add(((double) 1));
            lf.insert(0, ((double) 2));
            lf.set(1, ((double) i + 1));
            logger.info("{} {} {} {}", String.format(Locale.ROOT, "%.1f", ((double) lf.get(0))), String.format(Locale.ROOT, "%.1f", ((double) lf.get(1))), lf.indexOf(((double) 1)), String.valueOf(lf.contains(((double) 2))).toUpperCase());
            dd = new RtlDiccionario<String, Double>();
            dd.add("a", ((double) 0));
            dd.set("a", ((double) i));
            dd.addOrSet("b", ((double) 2));
            logger.info("{} {} {}", String.format(Locale.ROOT, "%.1f", ((double) dd.get("a"))), String.format(Locale.ROOT, "%.1f", ((double) dd.get("b"))), dd.count());
            dk = new RtlDiccionario<Long, String>();
            dk.add(((long) 1), "uno");
            dk.addOrSet(((long) i), "siete");
            dk.set(((long) 1), "UNO");
            logger.info("{} {} {} {}", dk.get(((long) 1)), String.valueOf(dk.containsKey(((long) i))).toUpperCase(), String.valueOf(dk.containsKey(((long) 2))).toUpperCase(), dk.count());
            dk.remove(((long) 1));
            logger.info("{}", dk.count());
            for (i = 1; i <= 3; i++) {
                fila[i - 1] = new RtlLista<Integer>();
                fila[i - 1].add(i * 10);
            }
            logger.info("{}", ((int) fila[0].get(0)) + ((int) fila[1].get(0)) + ((int) fila[2].get(0)));
            for (i = 1; i <= 3; i++) {
            }
            hojas = resizeItemArray(hojas, 2);
            hojas[0] = new RtlDiccionario<String, Integer>();
            hojas[1] = new RtlDiccionario<String, Integer>();
            hojas[0].add("x", 1);
            hojas[1].add("y", 2);
            hojas[1].set("y", 5);
            logger.info("{} {}", ((int) hojas[0].get("x")) + ((int) hojas[1].get("y")), hojas.length);
            it = new Item().create(50);
            logger.info("TItem");
            if (it != null) {
                it.destroy();
            }
            grupos = new RtlDiccionario<Integer, RtlLista<Integer>>();
            for (i = 1; i <= 6; i++) {
                if (!grupos.containsKey(i % 2)) {
                    grupos.add(i % 2, new RtlLista<Integer>());
                }
                grupos.get(i % 2).add(i);
            }
            logger.info("{} {} {}", suma(grupos.get(0)), suma(grupos.get(1)), grupos.get(1).count());
        }

        public int suma(RtlLista<Integer> lista) {
            int result = 0;
            int v2 = 0;
            RtlLista<Integer> coleccion5 = null;
            int posicion15 = 0;
            result = 0;
            coleccion5 = lista;
            posicion15 = 0;
            while (posicion15 < coleccion5.count()) {
                v2 = ((int) coleccion5.get(posicion15));
                posicion15++;
                result += v2;
            }
            return result;
        }

        public void volcar(RtlDiccionario<String, Integer> tabla) {
            RtlPar<String, Integer> p = null;
            RtlCadenas orden = null;
            RtlDiccionario<String, Integer> coleccion5 = null;
            int posicion15 = 0;
            orden = new RtlCadenas();
            coleccion5 = tabla;
            posicion15 = 0;
            while (posicion15 < coleccion5.count()) {
                p = coleccion5.pairAt(posicion15);
                posicion15++;
                orden.add(p.key() + "=" + String.valueOf(((int) p.value())));
            }
            orden.sort();
            logger.info("{} {}", tabla.count(), orden.commaText());
        }

        private RtlDiccionario<String, Integer>[] resizeItemArray(RtlDiccionario<String, Integer>[] source, int length) {
            RtlDiccionario<String, Integer>[] result = ((RtlDiccionario<String, Integer>[]) new RtlDiccionario[0]);
            int count = 0;
            int position = 0;
            result = ((RtlDiccionario<String, Integer>[]) new RtlDiccionario[length]);
            count = source.length;
            if (count > length) {
                count = length;
            }
            for (position = 0; position <= count - 1; position++) {
                result[position] = source[position];
            }
            return result;
        }

        class Item {
            public int n = 0;

            public Item create(int an) {
                this.n = an;
                return this;
            }

            public void destroy() {
                logger.info("free {}", this.n);
            }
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

        final class RtlLista<T> {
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
                    throw rtlFallo("EArgumentOutOfRangeException", "Argument out of range");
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

        final class RtlPar<K, V> {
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

        final class RtlDiccionario<K, V> {
            private final java.util.HashMap<K, V> map = new java.util.HashMap<>();
            private final java.util.ArrayList<K> keys = new java.util.ArrayList<>();

            private RuntimeException failure(String message) {
                return rtlFallo("EListError", message);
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
    }
}
