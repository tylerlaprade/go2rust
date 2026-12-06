package api

import (
	"fmt"

	"example.com/importerifacesgo/store"
)

// Getter is what the service reads from.
type Getter interface {
	Get(key string) (string, bool)
}

// Named things have a name.
type Named interface {
	Name() string
}

// Counted things count their lookups.
type Counted interface {
	Hits() int
}

// Source embeds two interfaces, each a trait of its own.
type Source interface {
	Named
	Counted
}

// Service reads through a Getter.
type Service struct {
	src Getter
}

func NewService(g Getter) *Service {
	return &Service{src: g}
}

// Default uses a store the package opens itself.
func Default() *Service {
	db := store.Open("default")
	db.Put("greeting", "hello")
	return NewService(db)
}

func (s *Service) Lookup(key string) string {
	if v, ok := s.src.Get(key); ok {
		return v
	}
	return "<missing>"
}

// Describe asserts a Source to the interfaces it may also implement.
func Describe(src Source) string {
	text := fmt.Sprintf("%s after %d hits", src.Name(), src.Hits())
	if g, ok := src.(Getter); ok {
		v, _ := g.Get("greeting")
		text += ", greeting " + v
	}
	if s, ok := src.(fmt.Stringer); ok {
		text += ", " + s.String()
	}
	return text
}
