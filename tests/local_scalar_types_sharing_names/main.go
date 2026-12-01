package main

import (
	"fmt"
	"sort"
	"strings"
)

// Level is a package-level type that the functions below declare again.
type Level bool

type Box[V any] struct{ v V }

func measure() int { return 4 }

var count = 7

func scores() {
	type Level int
	const (
		Low Level = iota
		Mid
		High
	)
	levels := []Level{High, Low, Mid}
	sort.Slice(levels, func(i, j int) bool { return levels[i] < levels[j] })
	fmt.Println(levels, Mid+1 == High)
	counts := map[Level]int{}
	for _, l := range levels {
		counts[l] += int(l) * 10
	}
	fmt.Println(counts[High], len(counts))
	double := func(l Level) Level { return l * 2 }
	fmt.Println(double(High), Level(7)/2)
	var x any = Mid
	fmt.Println(x)
	fmt.Printf("%v %T\n", x, x)
	if l, ok := x.(Level); ok {
		fmt.Println("level", l)
	}
	p := &levels[0]
	*p = *p + 5
	fmt.Println(levels[0], *p)
}

func names() {
	type Level string
	var parts []Level
	for _, w := range strings.Fields("a bb ccc") {
		parts = append(parts, Level(strings.ToUpper(w)))
	}
	joined := ""
	for _, part := range parts {
		joined += string(part)
	}
	fmt.Println(parts, joined, parts[1] < parts[2], len(parts[2]))
	fmt.Printf("%v|%s|%q\n", parts[0], parts[1], parts[2])
	var x any = parts[0]
	switch v := x.(type) {
	case string:
		fmt.Println("string", v)
	case Level:
		fmt.Println("Level", v)
	}
	b := Box[Level]{v: "boxed"}
	fmt.Println(b.v, b)
}

func flags() {
	type Level bool
	on := Level(true)
	fmt.Println(on, !on, on == Level(false))
}

func nested() {
	type step string
	if true {
		type step float64
		var s step = 2.5
		s *= 2
		var x any = s
		fmt.Printf("%v %T\n", x, x)
	}
	f := func() step { return step("after the block") }
	fmt.Println(f())
}

func shadows() {
	type measure int
	m := measure(5) * 2
	fmt.Println(m, measure(1)+m)
	fmt.Printf("%T\n", m)
	type count uint8
	var c count = 250
	c += 10
	fmt.Println(c)
}

func packageLevel() {
	var lv Level = true
	fmt.Println(lv, !lv, measure(), count)
}

func main() {
	scores()
	names()
	flags()
	nested()
	shadows()
	packageLevel()
	type Level float64
	var f Level = 1.25
	fmt.Println(f * 2)
}
