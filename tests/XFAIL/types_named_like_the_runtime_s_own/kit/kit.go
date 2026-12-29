package kit

type Map struct{ Of map[string]Slice }

type Slice []int

type Func func(Slice) Map

func (m Map) Len() int { return len(m.Of) }

func Sum(s []int) (total int) {
	for _, n := range s {
		total += n
	}
	return
}
