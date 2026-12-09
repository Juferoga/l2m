import unittest


def rtl_fallo(kind, message):
    return ValueError(f"{kind}: {message}")


class CollectionsTest(unittest.TestCase):
    def test_strings(self):
        s = RtlCadenas()
        s.set_text("b\r\nA\rc\n")
        self.assertEqual(s.text(), "b\nA\nc\n")
        s.exchange(0, 1)
        s.delete(2)
        s.insert(2, "C")
        self.assertEqual(s.index_of("B"), 1)
        s.set_sorted(True)
        self.assertEqual(s.add("B"), 1)
        s.set_duplicates(1)
        s.add("a")
        self.assertEqual(s.count(), 4)
        s.set_duplicates(2)
        with self.assertRaisesRegex(ValueError, "duplicates"):
            s.add("A")
        with self.assertRaisesRegex(ValueError, "sorted list"):
            s.insert(0, "x")
        with self.assertRaisesRegex(ValueError, "sorted list"):
            s.set(0, "x")
        s.set_sorted(False)
        s.clear()
        s.set_comma_text('one,"two,three","a""b",')
        self.assertEqual(s.comma_text(), 'one,"two,three","a""b",')
        s.set_delimiter("|")
        s.set_delimited_text('a|"b|c"')
        self.assertEqual(s.delimited_text(), 'a|"b|c"')
        s.set_value("id", "7")
        s.set_value("ID", "8")
        self.assertEqual(s.name(2), "ID")
        s.set_value_from_index(2, "9")
        self.assertEqual(s.value("id"), "9")
        self.assertEqual(s.value_from_index(2), "9")
        self.assertEqual(s.delimiter(), "|")
        self.assertEqual(s.duplicates(), 2)
        s.set_sorted(True)
        self.assertTrue(s.sorted())
        self.assertEqual(s.index_of("zzz"), -1)
        s.set_sorted(False)
        self.assertEqual(s.index_of("zzz"), -1)
        s.set_text("tail")
        self.assertEqual(s.text(), "tail\n")
        s.set_comma_text('  ""  ')
        self.assertEqual(s.comma_text(), '""')
        with self.assertRaisesRegex(ValueError, "out of bounds"):
            s.get(-1)

    def test_list(self):
        l = RtlLista()
        l.add(4)
        l.insert(0, 1)
        l.set(0, 8)
        l.exchange(0, 1)
        l.sort()
        self.assertEqual(l.get(0), 4)
        self.assertEqual(l.index_of(8), 1)
        self.assertTrue(l.contains(8))
        self.assertEqual(l.remove(8), 1)
        self.assertEqual(l.remove(8), -1)
        l.delete(0)
        l.clear()
        self.assertEqual(l.count(), 0)
        l.set_owns(True)
        self.assertTrue(l.owns())
        with self.assertRaisesRegex(ValueError, "out of range"):
            l.get(0)

    def test_dictionary(self):
        d = RtlDiccionario()
        d.add("x", 1)
        with self.assertRaisesRegex(ValueError, "Duplicates"):
            d.add("x", 2)
        with self.assertRaisesRegex(ValueError, "does not exist"):
            d.get("y")
        with self.assertRaisesRegex(ValueError, "not found"):
            d.set("y", 2)
        d.set("x", 2)
        d.add_or_set("y", 3)
        self.assertEqual(d.get("x"), 2)
        self.assertTrue(d.contains_key("y"))
        self.assertEqual(d.pair_at(1).key(), "y")
        d.remove("x")
        self.assertEqual(d.pair_at(0).value(), 3)
        d.clear()
        self.assertEqual(d.count(), 0)

    def test_bits(self):
        self.assertEqual(_rtl_shl(0x7FFFFFFF, 1, 32), -2)
        self.assertEqual(_rtl_shl(1, 33, 32), 2)
        self.assertEqual(_rtl_shl(1, 63, 64), -9223372036854775808)
        self.assertEqual(_rtl_shr(-1, 28, 32), 15)
        self.assertEqual(_rtl_shr(-1, 28, 64), 68719476735)
        self.assertEqual(_rtl_shr(-1, 32, 32), -1)
        self.assertEqual(_rtl_shr(-16, 34, 32), 1073741820)


suite = unittest.defaultTestLoader.loadTestsFromTestCase(CollectionsTest)
if not unittest.TextTestRunner().run(suite).wasSuccessful():
    raise AssertionError("RTL collection tests failed")
