type RtlCadenas struct {
	items    []string
	isSorted bool
	dups     int
	sep      string
}

func newRtlCadenas() *RtlCadenas {
	return &RtlCadenas{sep: ","}
}

func (l *RtlCadenas) fail(message string) {
	rtlFallo("EStringListError", message)
}

func (l *RtlCadenas) check(index, limit int) {
	if index < 0 || index >= limit {
		l.fail(fmt.Sprintf("List index (%d) out of bounds", index))
	}
}

func rtlLowered(text string) string {
	out := []rune(text)
	for at, c := range out {
		if c >= 'A' && c <= 'Z' {
			out[at] = c + 32
		}
	}
	return string(out)
}

func rtlCompareText(left, right string) int {
	return strings.Compare(rtlLowered(left), rtlLowered(right))
}

func (l *RtlCadenas) find(value string) int {
	low, high := 0, len(l.items)-1
	found := false
	for low <= high {
		middle := low + (high-low)/2
		result := rtlCompareText(l.items[middle], value)
		if result < 0 {
			low = middle + 1
		} else {
			high = middle - 1
			if result == 0 {
				found = true
				if l.dups != 1 {
					low = middle
				}
			}
		}
	}
	if found {
		return low
	}
	return -1 - low
}

func (l *RtlCadenas) count() int {
	return len(l.items)
}

func (l *RtlCadenas) get(index int) string {
	l.check(index, len(l.items))
	return l.items[index]
}

func (l *RtlCadenas) set(index int, value string) {
	if l.isSorted {
		l.fail("Operation not allowed on sorted list")
	}
	l.check(index, len(l.items))
	l.items[index] = value
}

func (l *RtlCadenas) add(value string) int {
	if !l.isSorted {
		l.items = append(l.items, value)
		return len(l.items) - 1
	}
	found := l.find(value)
	if found >= 0 && l.dups == 0 {
		return found
	}
	if found >= 0 && l.dups == 2 {
		l.fail("String list does not allow duplicates")
	}
	at := found
	if found < 0 {
		at = -1 - found
	}
	l.items = append(l.items[:at], append([]string{value}, l.items[at:]...)...)
	return at
}

func (l *RtlCadenas) insert(index int, value string) {
	if l.isSorted {
		l.fail("Operation not allowed on sorted list")
	}
	l.check(index, len(l.items)+1)
	l.items = append(l.items[:index], append([]string{value}, l.items[index:]...)...)
}

func (l *RtlCadenas) delete(index int) {
	l.check(index, len(l.items))
	l.items = append(l.items[:index], l.items[index+1:]...)
}

func (l *RtlCadenas) clear() {
	l.items = nil
}

func (l *RtlCadenas) indexOf(value string) int {
	if l.isSorted {
		if found := l.find(value); found >= 0 {
			return found
		}
		return -1
	}
	for at, item := range l.items {
		if rtlCompareText(item, value) == 0 {
			return at
		}
	}
	return -1
}

func (l *RtlCadenas) exchange(first, second int) {
	l.check(first, len(l.items))
	l.check(second, len(l.items))
	l.items[first], l.items[second] = l.items[second], l.items[first]
}

func (l *RtlCadenas) sort() {
	sort.SliceStable(l.items, func(a, b int) bool {
		return rtlCompareText(l.items[a], l.items[b]) < 0
	})
}

func (l *RtlCadenas) text() string {
	var out strings.Builder
	for _, item := range l.items {
		out.WriteString(item)
		out.WriteString("\n")
	}
	return out.String()
}

func (l *RtlCadenas) setText(value string) {
	l.items = nil
	value = strings.ReplaceAll(strings.ReplaceAll(value, "\r\n", "\n"), "\r", "\n")
	lines := strings.Split(value, "\n")
	if lines[len(lines)-1] == "" {
		lines = lines[:len(lines)-1]
	}
	for _, line := range lines {
		l.add(line)
	}
}

func (l *RtlCadenas) joined(separator rune) string {
	if len(l.items) == 1 && l.items[0] == "" {
		return "\"\""
	}
	out := make([]string, 0, len(l.items))
	for _, item := range l.items {
		quoted := strings.ContainsFunc(item, func(c rune) bool {
			return c <= ' ' || c == '"' || c == separator
		})
		if quoted {
			item = "\"" + strings.ReplaceAll(item, "\"", "\"\"") + "\""
		}
		out = append(out, item)
	}
	return strings.Join(out, string(separator))
}

func (l *RtlCadenas) split(text string, separator rune) {
	l.items = nil
	value := []rune(text)
	length := len(value)
	at := 0
	first := true
	for at < length {
		if !first && value[at] == separator {
			at++
		}
		for at < length && value[at] <= ' ' {
			at++
		}
		if at < length {
			if value[at] == '"' {
				var item []rune
				end := at + 1
				for end < length && (value[end] != '"' || (end+1 < length && value[end+1] == '"')) {
					if value[end] == '"' {
						end++
					}
					item = append(item, value[end])
					end++
				}
				l.add(string(item))
				at = end + 1
			} else {
				end := at
				for end < length && value[end] > ' ' && value[end] != separator {
					end++
				}
				l.add(string(value[at:end]))
				at = end
			}
		} else if !first {
			l.add("")
		}
		for at < length && value[at] <= ' ' {
			at++
		}
		first = false
	}
}

func (l *RtlCadenas) commaText() string {
	return l.joined(',')
}

func (l *RtlCadenas) setCommaText(value string) {
	l.split(value, ',')
}

func (l *RtlCadenas) delimitedText() string {
	return l.joined([]rune(l.sep)[0])
}

func (l *RtlCadenas) setDelimitedText(value string) {
	l.split(value, []rune(l.sep)[0])
}

func (l *RtlCadenas) delimiter() string {
	return l.sep
}

func (l *RtlCadenas) setDelimiter(value string) {
	if value == "" {
		l.sep = "\x00"
	} else {
		l.sep = string([]rune(value)[0])
	}
}

func (l *RtlCadenas) name(index int) string {
	item := l.get(index)
	if at := strings.Index(item, "="); at >= 0 {
		return item[:at]
	}
	return ""
}

func (l *RtlCadenas) indexOfName(key string) int {
	for at, item := range l.items {
		if equal := strings.Index(item, "="); equal >= 0 && rtlCompareText(item[:equal], key) == 0 {
			return at
		}
	}
	return -1
}

func (l *RtlCadenas) value(key string) string {
	at := l.indexOfName(key)
	if at < 0 {
		return ""
	}
	item := l.items[at]
	return item[strings.Index(item, "=")+1:]
}

func (l *RtlCadenas) setValue(key, value string) {
	if at := l.indexOfName(key); at >= 0 {
		l.set(at, key+"="+value)
	} else {
		l.add(key + "=" + value)
	}
}

func (l *RtlCadenas) valueFromIndex(index int) string {
	item := l.get(index)
	if at := strings.Index(item, "="); at >= 0 {
		return item[at+1:]
	}
	return item
}

func (l *RtlCadenas) setValueFromIndex(index int, value string) {
	l.set(index, l.name(index)+"="+value)
}

func (l *RtlCadenas) sorted() bool {
	return l.isSorted
}

func (l *RtlCadenas) setSorted(value bool) {
	if value && !l.isSorted {
		l.sort()
	}
	l.isSorted = value
}

func (l *RtlCadenas) duplicates() int {
	return l.dups
}

func (l *RtlCadenas) setDuplicates(value int) {
	l.dups = value
}
