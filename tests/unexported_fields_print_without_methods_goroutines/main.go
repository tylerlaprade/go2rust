// fmt calls no String or Error method on a value it reaches through an
// unexported struct field, nor on anything inside that value: a struct, a
// number, a slice element or a map value there prints plainly. Reached
// through an exported field, or printed directly, each prints through its
// method.
package main

import "fmt"

type level int

func (l level) String() string { return "L" }

type inner struct{ v level }

func (i inner) String() string { return "I" }

type outer struct {
	in  inner
	Out inner
	m   map[string]level
}

type temp float64

func (t temp) String() string { return fmt.Sprintf("%.1f°", float64(t)) }

type errCode struct{ code int }

func (e errCode) Error() string { return fmt.Sprintf("error %d", e.code) }

type reading struct {
	Where string
	at    temp
	At    temp
	last  []temp
	Hist  []temp
	fail  errCode
	Fail  errCode
	byKey map[string]inner
	ByKey map[string]inner
}

type Value struct{ n int }

func (v Value) String() string { return fmt.Sprintf("v%d", v.n) }

type Section map[string]Value

type config struct {
	sections map[string]Section
	Sections map[string]Section
}

func main() {
	fmt.Println(outer{inner{3}, inner{4}, map[string]level{"a": 1}})
	fmt.Printf("%+v\n", outer{})
	r := reading{
		Where: "lab",
		at:    21.5, At: 22.25,
		last: []temp{1, 2.5}, Hist: []temp{3},
		fail: errCode{7}, Fail: errCode{8},
		byKey: map[string]inner{"k": {1}}, ByKey: map[string]inner{"k": {2}},
	}
	fmt.Println(r)
	fmt.Printf("%v|%s|%v\n", r.at, r.last, r.fail)
	fmt.Println(inner{5}, level(2), []inner{{1}}, temp(0.5))
	c := config{
		sections: map[string]Section{"a": {"x": {1}}},
		Sections: map[string]Section{"b": {"y": {2}}},
	}
	fmt.Println(c)
	fmt.Println(c.sections, Section{"z": {3}})
	fmt.Println([]outer{{in: inner{6}}}, map[string]outer{"o": {Out: inner{7}}})

	// The same printed from a goroutine, so every value is behind a lock.
	done := make(chan string)
	go func() { done <- fmt.Sprint(r, c) }()
	fmt.Println(<-done)
}
