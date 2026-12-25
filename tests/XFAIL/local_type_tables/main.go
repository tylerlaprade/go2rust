package main

import (
	"fmt"
	"reflect"
)

func nested(n int) string {
	type outer struct {
		Name  string
		Count int
	}
	kept := outer{"kept", n}
	{
		type outer struct{ Inner bool }
		fmt.Printf("%T %+v\n", outer{true}, outer{n > 1})
	}
	return fmt.Sprintf("%T %+v", kept, kept)
}

func labeled(n int) any {
again:
	type marked struct{ K int }
	n--
	if n > 0 {
		goto again
	}
	return marked{n}
}

func forever(out chan<- any) int {
	type tick struct{ At int }
	for i := 0; ; i++ {
		out <- tick{i}
		if i == 2 {
			close(out)
			select {}
		}
	}
}

func chosen(n int) any {
	switch {
	case n > 0:
		type positive int
		return positive(n)
	default:
		type other []string
		return other{"zero", "or less"}
	}
}

func generic[T any](v T) any {
	type box struct{ Value T }
	return box{v}
}

func panics() (caught any) {
	defer func() {
		type reason struct{ Text string }
		caught = reason{fmt.Sprint(recover())}
	}()
	type failure struct{ Code int }
	panic(failure{7})
}

func main() {
	fmt.Println(nested(2))
	fmt.Printf("%T %+v\n", labeled(5), labeled(5))

	ticks := make(chan any)
	go forever(ticks)
	for t := range ticks {
		fmt.Printf("%T %+v\n", t, t)
	}

	for _, n := range []int{4, 0} {
		v := chosen(n)
		fmt.Printf("%T %v %v\n", v, v, reflect.TypeOf(v).Kind())
	}

	fmt.Printf("%+v %+v\n", generic(3), generic("three"))
	fmt.Println(reflect.TypeOf(generic(3)) == reflect.TypeOf(generic("three")))

	fmt.Printf("%T %+v\n", panics(), panics())

	describe := func(v any) string {
		type shown struct {
			Kind   reflect.Kind
			Fields int
		}
		t := reflect.TypeOf(v)
		return fmt.Sprintf("%T%+v", shown{}, shown{t.Kind(), t.NumField()})
	}
	fmt.Println(describe(labeled(1)))
}
