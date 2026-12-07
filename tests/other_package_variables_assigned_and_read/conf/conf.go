package conf

import "strconv"

type Settings struct {
	Level int
	Name  string
}

func (s *Settings) String() string { return s.Name + "@" + strconv.Itoa(s.Level) }

type Handler func(string) string

var (
	Names    []string
	Count    int
	Debug    bool
	Prefix   = "> "
	Limits   = map[string]int{"base": 1}
	Hook     Handler
	Current  *Settings
	Default  = &Settings{Level: 1, Name: "default"}
	Handlers = map[string]Handler{}
)

func Register(name string, h Handler) {
	Handlers[name] = h
	Names = append(Names, name)
}

func Show(s string) string {
	if Hook != nil {
		s = Hook(s)
	}
	return Prefix + s
}
