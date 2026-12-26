package main

import (
	"fmt"
	"reflect"
)

func main() {
	plain := make([]struct{}, 8)
	plain = append(plain, struct{}{})
	fmt.Println(len(plain), cap(plain))

	held := reflect.ValueOf(make([]struct{}, 8))
	held = reflect.Append(held, reflect.ValueOf(struct{}{}))
	fmt.Println(held.Len(), held.Cap())
	held = reflect.AppendSlice(held, held)
	fmt.Println(held.Len(), held.Cap())

	grown := reflect.ValueOf(&[][0]int{{}, {}}).Elem()
	grown.Grow(3)
	fmt.Println(grown.Len(), grown.Cap())
}
