type RtlLista[T any] struct {
	items     []T
	ownsItems bool
}

func newRtlLista[T any](owns ...bool) *RtlLista[T] {
	return &RtlLista[T]{ownsItems: len(owns) > 0 && owns[0]}
}

func (l *RtlLista[T]) check(index, limit int) {
	if index < 0 || index >= limit {
		rtlFallo("EArgumentOutOfRangeException", "Argument out of range")
	}
}

func (l *RtlLista[T]) count() int {
	return len(l.items)
}

func (l *RtlLista[T]) get(index int) T {
	l.check(index, len(l.items))
	return l.items[index]
}

func (l *RtlLista[T]) set(index int, value T) {
	l.check(index, len(l.items))
	l.items[index] = value
}

func (l *RtlLista[T]) add(value T) int {
	l.items = append(l.items, value)
	return len(l.items) - 1
}

func (l *RtlLista[T]) insert(index int, value T) {
	l.check(index, len(l.items)+1)
	l.items = append(l.items[:index], append([]T{value}, l.items[index:]...)...)
}

func (l *RtlLista[T]) delete(index int) {
	l.check(index, len(l.items))
	l.items = append(l.items[:index], l.items[index+1:]...)
}

func (l *RtlLista[T]) clear() {
	l.items = nil
}

func (l *RtlLista[T]) indexOf(value T) int {
	for at, item := range l.items {
		if any(item) == any(value) {
			return at
		}
	}
	return -1
}

func (l *RtlLista[T]) contains(value T) bool {
	return l.indexOf(value) >= 0
}

func (l *RtlLista[T]) remove(value T) int {
	at := l.indexOf(value)
	if at >= 0 {
		l.items = append(l.items[:at], l.items[at+1:]...)
	}
	return at
}

func (l *RtlLista[T]) exchange(first, second int) {
	l.check(first, len(l.items))
	l.check(second, len(l.items))
	l.items[first], l.items[second] = l.items[second], l.items[first]
}

func (l *RtlLista[T]) sort() {
	sort.SliceStable(l.items, func(a, b int) bool {
		switch left := any(l.items[a]).(type) {
		case int:
			return left < any(l.items[b]).(int)
		case int64:
			return left < any(l.items[b]).(int64)
		case float64:
			return left < any(l.items[b]).(float64)
		case string:
			return left < any(l.items[b]).(string)
		}
		return false
	})
}

func (l *RtlLista[T]) owns() bool {
	return l.ownsItems
}

func (l *RtlLista[T]) setOwns(value bool) {
	l.ownsItems = value
}
