// Instances of generic types embedded in structs, directly, through a
// pointer and through an alias: their methods are promoted, the embedded
// field is named after the generic type or the alias, and %+v prints that
// name.
package main

import "fmt"

type Store[T any] struct {
	items []T
}

func (s *Store[T]) Add(v T)  { s.items = append(s.items, v) }
func (s *Store[T]) Len() int { return len(s.items) }
func (s Store[T]) All() []T  { return s.items }

type Pair[K comparable, V any] struct {
	Key K
	Val V
}

func (p Pair[K, V]) String() string { return fmt.Sprintf("%v=%v", p.Key, p.Val) }

type User struct{ Name string }

type Users struct {
	Store[User]
	admin string
}

type Counter struct {
	*Store[int]
}

type Setting = Pair[string, bool]

type Config struct {
	Setting
	Pair[string, int]
}

func main() {
	var u Users
	u.Add(User{"ann"})
	u.Store.Add(User{"bob"})
	u.admin = "ann"
	fmt.Println(u.Len(), u.All(), u.Store.items[1].Name, u.admin)
	fmt.Printf("%+v\n", u)
	v := Users{Store: Store[User]{items: []User{{"cy"}}}, admin: "cy"}
	fmt.Println(v.Len(), v.Store.All())

	c := Counter{&Store[int]{}}
	c.Add(3)
	c.Store.Add(4)
	fmt.Println(c.Len(), c.All(), c.Store.Len())

	cfg := Config{Setting{"debug", true}, Pair[string, int]{"level", 2}}
	fmt.Println(cfg.Setting, cfg.Pair, cfg.Setting.Key, cfg.Pair.Val)
	fmt.Printf("%+v\n", cfg)
}
