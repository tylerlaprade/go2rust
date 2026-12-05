// A recovered runtime error has Go's text: each out-of-range bound of a
// two- or three-index slice expression, of a slice or a string, is named as
// Go names it, and a failed type assertion is an error, as Go's
// *runtime.TypeAssertionError is.
package main

import "fmt"

func try(f func()) {
	defer func() { fmt.Println(recover()) }()
	f()
}

func main() {
	s := make([]int, 2, 3)
	lo, hi, mx := 2, 5, 9
	try(func() { _ = s[lo:hi] })
	try(func() { _ = s[3:lo] })
	try(func() { _ = s[1:2:mx] })
	try(func() { _ = s[0:3:lo] })
	try(func() { _ = s[lo:1:3] })
	try(func() { _ = s[:hi] })
	try(func() { _ = s[hi:] })
	fmt.Println(len(s[1:3]), cap(s[1:3:3]))
	b := []byte("abc")
	try(func() { _ = b[lo:hi] })
	str := "abc"
	try(func() { _ = str[1:hi] })
	try(func() { _ = str[lo:1] })
	try(func() { _ = str[hi:] })
	var x any = "s"
	try(func() { _ = x.(int) })
	var none any
	try(func() { _ = none.(string) })
	err := func() (err error) {
		defer func() {
			if r := recover(); r != nil {
				err = r.(error)
			}
		}()
		_ = x.(float64)
		return nil
	}()
	fmt.Println("as error:", err)
}
