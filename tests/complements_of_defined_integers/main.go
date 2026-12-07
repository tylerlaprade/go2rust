// The complement ^f of a value of a defined integer type with a String
// method, printed or stored: it is a value of the type, which prints with
// the type's String, as -t of a defined signed integer does.
package main

import "fmt"

type Flags uint8

const (
	Read Flags = 1 << iota
	Write
	Exec
)

func (f Flags) String() string {
	s := ""
	for i, n := range []string{"r", "w", "x"} {
		if f&(1<<i) != 0 {
			s += n
		} else {
			s += "-"
		}
	}
	return s
}

type Temp int

func (t Temp) String() string { return fmt.Sprintf("%d°", int(t)) }

func main() {
	f := Read | Exec
	fmt.Println(f, ^f, ^(f | Write), -Temp(3))
	fmt.Printf("%v %s %d\n", ^f, ^Read, ^f)
	fmt.Println(fmt.Sprint(^Exec), []Flags{^f, f})
	masks := map[string]Flags{"not-read": ^Read}
	fmt.Println(masks["not-read"], masks["not-read"]&Write != 0)
	var any1 any = ^f
	if g, ok := any1.(Flags); ok {
		fmt.Println("flags", g, uint8(g))
	}
	t := Temp(7)
	fmt.Println(-t, ^t, -(t + 1))
}
