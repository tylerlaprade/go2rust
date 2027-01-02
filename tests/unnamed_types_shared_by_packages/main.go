package main

import (
	"fmt"
	"reflect"
	"runtime"

	"example/a"
	"example/b"
	"example/c"
	"example/pkg1"
	"example/pkg2"
)

func same(name string, x, y any) {
	tx, ty := reflect.TypeOf(x), reflect.TypeOf(y)
	fmt.Print(name, " ", tx, " ", tx == ty)
	if tx.Comparable() {
		m := map[any]string{x: "found"}
		fmt.Print(" ", x == y, " ", m[y] == "found")
	}
	types := map[reflect.Type]int{tx: 1}
	fmt.Println(" ", types[ty], reflect.DeepEqual(x, y), tx.ConvertibleTo(ty), tx.AssignableTo(ty))
}

func main() {
	_, ok := b.V.(struct{ X int })
	fmt.Println(a.V == b.V, ok, reflect.TypeOf(a.V) == reflect.TypeOf(b.V))
	same("plain", a.V, b.V)
	same("hidden", a.Hidden, b.Hidden)
	same("local", a.Local(), b.Local())
	same("own", c.Boxed(), a.Many[10])
	same("generic", a.Generic(3), b.Generic(3))
	same("generic shape", a.Generic(struct{ X int }{1}), b.Generic(struct{ X int }{1}))
	same("asker", a.Asker, b.Asker)
	for i := range a.Many {
		same(fmt.Sprint("many ", i), a.Many[i], b.Many[i])
	}

	a.Direct.X = 3
	b.Direct = a.Direct
	p := &a.Direct
	p.S = "s"
	b.Direct, a.Direct = a.Direct, b.Direct
	fmt.Println(a.Direct, b.Direct, a.Direct == b.Direct)
	k := a.Keep(b.Keep{F: func(s struct{ X int }) struct{ Y int } { return struct{ Y int }{s.X + 1} }, I: c.T{3}})
	fmt.Println(k.F(struct{ X int }{4}).Y, k.I.Twice())

	for _, v := range []any{a.V, a.Many[0], b.Many[1], b.Many[2], a.Many[3], a.Many[5], b.Many[6], a.Many[7], b.Many[8]} {
		switch v := v.(type) {
		case struct{ X int }:
			fmt.Println("struct", v.X)
		case []struct{ X int }:
			fmt.Println("slice", v[0].X)
		case map[string]struct{ X int }:
			fmt.Println("map", v["k"].X)
		case *struct{ Y struct{ X int } }:
			fmt.Println("pointer", v.Y.X)
		case [2]struct{ X int }:
			fmt.Println("array", v[1].X)
		case func(struct{ X int }) struct{ Y int }:
			fmt.Println("func", v(struct{ X int }{2}).Y)
		case c.Box[struct{ X int }]:
			fmt.Println("box", v.V.X)
		case struct{ c.T }:
			fmt.Println("embedded", v.Twice())
		case *struct {
			*c.T
			X int
		}:
			v.Grow(2)
			fmt.Println("embedded pointer", v.Twice())
		default:
			fmt.Printf("none %T\n", v)
		}
	}
	fmt.Println(a.Asks(b.Many[8]))
	fmt.Println(b.Asks(a.Many[8]))
	fmt.Println(b.Asker.(func(interface{ Twice() int }) int)(c.T{5}))
	made := reflect.StructOf([]reflect.StructField{{Name: "X", Type: reflect.TypeFor[int]()}})
	fmt.Println(made == reflect.TypeOf(a.V), made == reflect.TypeOf(b.V), made == reflect.TypeFor[struct{ X int }]())
	fmt.Println(reflect.Zero(made).Interface() == any(struct{ X int }{}), c.Key(map[any]string{a.V: "a"}, struct{ X int }{1}))
	ch := a.Many[4].(chan struct{ X int })
	ch <- struct{ X int }{5}
	fmt.Println((<-ch).X)
	reflect.ValueOf(&b.Direct).Elem().Set(reflect.ValueOf(a.Direct))
	fmt.Println(reflect.ValueOf(b.Many[5]).Call([]reflect.Value{reflect.ValueOf(a.V)})[0])
	fmt.Println(pkg1.T == pkg2.T, pkg1.U == pkg2.U, pkg1.V == pkg2.V, pkg1.W == pkg2.W)
	pkg1.T, pkg2.U, pkg1.W = pkg2.T, pkg1.U, pkg2.W
	fmt.Println(reflect.TypeOf(pkg1.T) == reflect.TypeOf(pkg2.T), reflect.TypeOf(pkg1.V) == reflect.TypeOf(pkg2.V), reflect.TypeOf(&pkg1.W) == reflect.TypeOf(&pkg2.W))

	var stats runtime.MemStats
	runtime.ReadMemStats(&stats)
	class := struct {
		Size    uint32
		Mallocs uint64
		Frees   uint64
	}{Size: stats.BySize[2].Size}
	last := stats.BySize[60]
	last.Mallocs, last.Frees = 0, 0
	fmt.Println(class, last, len(stats.BySize), reflect.TypeOf(class) == reflect.TypeOf(stats.BySize[0]))
	fmt.Printf("%T %d\n", stats.BySize, reflect.TypeOf(stats).Size())
}
