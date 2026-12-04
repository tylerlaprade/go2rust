// A pointer to a number, a string or a bool prints as fmt prints it: <nil>
// when it is nil, with Println, Sprint and Printf's %v, and an address
// otherwise. Printing a nil one used to read its pointee and panic.
package main

import "fmt"

type T struct{ A int }

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	var ip *int
	fmt.Println(ip == nil)
	fmt.Println(ip)
	fmt.Println(fmt.Sprint(ip))
	fmt.Printf("%v\n", ip)
	var tp *T
	fmt.Println(tp, fmt.Sprint(tp))
	var sp *string
	fmt.Println(sp)
}

func init() {
	x := 5
	p := &x
	s := fmt.Sprint(p)
	fmt.Println(len(s) > 2 && s[:2] == "0x", *p)
	var g *float64
	fmt.Printf("%v|%d\n", g, 3)
}
