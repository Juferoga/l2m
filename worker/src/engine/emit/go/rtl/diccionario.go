type RtlPar[K comparable, V any] struct {
	k K
	v V
}

func (p *RtlPar[K, V]) key() K {
	return p.k
}

func (p *RtlPar[K, V]) value() V {
	return p.v
}

type RtlDiccionario[K comparable, V any] struct {
	values map[K]V
	keys   []K
}

func newRtlDiccionario[K comparable, V any]() *RtlDiccionario[K, V] {
	return &RtlDiccionario[K, V]{values: map[K]V{}}
}

func (d *RtlDiccionario[K, V]) count() int {
	return len(d.keys)
}

func (d *RtlDiccionario[K, V]) get(key K) V {
	value, found := d.values[key]
	if !found {
		rtlFallo("EListError", "Dictionary key does not exist")
	}
	return value
}

func (d *RtlDiccionario[K, V]) set(key K, value V) {
	if _, found := d.values[key]; !found {
		rtlFallo("EListError", "Item not found")
	}
	d.values[key] = value
}

func (d *RtlDiccionario[K, V]) add(key K, value V) {
	if _, found := d.values[key]; found {
		rtlFallo("EListError", "Duplicates not allowed in dictionary")
	}
	d.values[key] = value
	d.keys = append(d.keys, key)
}

func (d *RtlDiccionario[K, V]) addOrSet(key K, value V) {
	if _, found := d.values[key]; !found {
		d.keys = append(d.keys, key)
	}
	d.values[key] = value
}

func (d *RtlDiccionario[K, V]) remove(key K) {
	if _, found := d.values[key]; !found {
		return
	}
	delete(d.values, key)
	for at, item := range d.keys {
		if item == key {
			d.keys = append(d.keys[:at], d.keys[at+1:]...)
			return
		}
	}
}

func (d *RtlDiccionario[K, V]) containsKey(key K) bool {
	_, found := d.values[key]
	return found
}

func (d *RtlDiccionario[K, V]) clear() {
	d.values = map[K]V{}
	d.keys = nil
}

func (d *RtlDiccionario[K, V]) pairAt(index int) *RtlPar[K, V] {
	key := d.keys[index]
	return &RtlPar[K, V]{k: key, v: d.values[key]}
}
