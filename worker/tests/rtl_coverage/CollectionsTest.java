// Compiled in the same enclosing class as the runtime fragments.
static RuntimeException rtlFallo(String kind, String message) {
    return new IllegalArgumentException(kind + ": " + message);
}

static void fails(String message, Runnable operation) {
    try {
        operation.run();
        throw new AssertionError("Expected " + message);
    } catch (IllegalArgumentException error) {
        assert error.getMessage().contains(message) : error;
    }
}

public static void main(String[] args) {
    var test = new CollectionsTest();
    var s = test.new RtlCadenas();
    s.setText("b\r\nA\rc\n");
    assert s.text().equals("b\nA\nc\n");
    s.exchange(0, 1);
    s.delete(2);
    s.insert(2, "C");
    assert s.indexOf("B") == 1;
    s.setSorted(true);
    assert s.add("B") == 1;
    s.setDuplicates(1);
    s.add("a");
    assert s.count() == 4;
    s.setDuplicates(2);
    fails("duplicates", () -> s.add("A"));
    fails("sorted list", () -> s.insert(0, "x"));
    fails("sorted list", () -> s.set(0, "x"));
    s.setSorted(false);
    s.clear();
    s.setCommaText("one,\"two,three\",\"a\"\"b\",");
    assert s.commaText().equals("one,\"two,three\",\"a\"\"b\",");
    s.setDelimiter("|");
    s.setDelimitedText("a|\"b|c\"");
    assert s.delimitedText().equals("a|\"b|c\"");
    s.setValue("id", "7");
    s.setValue("ID", "8");
    assert s.name(2).equals("ID");
    s.setValueFromIndex(2, "9");
    assert s.value("id").equals("9");
    assert s.valueFromIndex(2).equals("9");
    assert s.delimiter().equals("|");
    assert s.duplicates() == 2;
    s.setSorted(true);
    assert s.sorted();
    assert s.indexOf("zzz") == -1;
    s.setSorted(false);
    assert s.indexOf("zzz") == -1;
    s.setText("tail");
    assert s.text().equals("tail\n");
    s.setCommaText("  \"\"  ");
    assert s.commaText().equals("\"\"");
    fails("out of bounds", () -> s.get(-1));

    var l = test.new RtlLista<Integer>();
    l.add(4);
    l.insert(0, 1);
    l.set(0, 8);
    l.exchange(0, 1);
    l.sort();
    assert l.get(0) == 4;
    assert l.indexOf(8) == 1;
    assert l.contains(8);
    assert l.remove(8) == 1;
    assert l.remove(8) == -1;
    l.delete(0);
    l.clear();
    assert l.count() == 0;
    l.setOwns(true);
    assert l.owns();
    fails("out of range", () -> l.get(0));

    var decimals = test.new RtlLista<java.math.BigDecimal>();
    decimals.add(new java.math.BigDecimal("1.00"));
    assert decimals.contains(new java.math.BigDecimal("1.0"));

    var d = test.new RtlDiccionario<String, Integer>();
    d.add("x", 1);
    fails("Duplicates", () -> d.add("x", 2));
    fails("does not exist", () -> d.get("y"));
    fails("not found", () -> d.set("y", 2));
    d.set("x", 2);
    d.addOrSet("y", 3);
    assert d.get("x") == 2;
    assert d.containsKey("y");
    assert d.pairAt(1).key().equals("y");
    d.remove("x");
    assert d.pairAt(0).value() == 3;
    d.clear();
    assert d.count() == 0;
}
