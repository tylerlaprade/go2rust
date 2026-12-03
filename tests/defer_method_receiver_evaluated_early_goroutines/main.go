package main

import "fmt"

// defer x.M(args) evaluates x and args when the defer statement runs. A
// value receiver or an interface value assigned later is not the one the
// deferred call uses, and x.M of a nil interface panics at the defer.
type Closer interface{ Close(suffix string) }

type named struct{ name string }

func (n named) Close(suffix string) { fmt.Println("close", n.name+suffix) }

type ptr struct{ name string }

func (p *ptr) Close(suffix string) { fmt.Println("close ptr", p.name+suffix) }

type celsius float64

func (c celsius) Show() { fmt.Println("celsius", float64(c)) }

func swap() {
	var x Closer = named{"first"}
	defer x.Close("!")
	x = named{"second"}

	p := &ptr{"a"}
	defer p.Close("?")
	p = &ptr{"b"}

	shared := &ptr{"c"}
	defer shared.Close(".")
	shared.name = "d"

	v := named{"v1"}
	defer v.Close("")
	v.name = "v2"

	t := celsius(20)
	defer t.Show()
	t = 30

	var y Closer = &ptr{"y1"}
	defer y.Close("")
	y = &ptr{"y2"}
	fmt.Println("end of swap", x, v.name, t, y != nil)
}

func nilDefer() (err error) {
	defer func() {
		if r := recover(); r != nil {
			err = fmt.Errorf("recovered: %v", r)
		}
	}()
	var x Closer
	defer x.Close("")
	fmt.Println("not reached")
	return nil
}

// The same program with a goroutine, so every value is behind a lock.
func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done

	swap()
	fmt.Println(nilDefer())
}
