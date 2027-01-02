// Function values of one function hold its code: %p and
// reflect.Value.Pointer give one address for all of them, as gc gives
// the function's code pointer. Each function value printed an address
// of its own.
package main

import (
	"fmt"
	"reflect"
)

func isOdd(n int) bool  { return n%2 == 1 }
func isEven(n int) bool { return n%2 == 0 }

func main() {
	var value func(int) bool
	value = isOdd
	fmt.Println("value is isOdd:", fmt.Sprintf("%p", value) == fmt.Sprintf("%p", isOdd))
	fmt.Println("isEven is isOdd:", fmt.Sprintf("%p", isEven) == fmt.Sprintf("%p", isOdd))
	fmt.Println("same pointer:", reflect.ValueOf(value).Pointer() == reflect.ValueOf(isOdd).Pointer())
	var none func()
	fmt.Println("nil:", reflect.ValueOf(none).Pointer() == 0, fmt.Sprintf("%p", none))
}
