package empties

type Empty struct{ Name string }

type Set map[string]struct{}

func (s Set) Add(name string) struct{} {
	s[name] = struct{}{}
	return s[name]
}
