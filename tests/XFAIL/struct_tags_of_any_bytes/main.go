package main

import (
	"fmt"
	"reflect"
	"unsafe"
)

type record struct {
	A int    "\xff"
	B string "key:\"\x80\\\" caf\u00e9\n"
	c int    "\xe4\xb8"
	_ int    "\xfe"
	D int    `json:"d"`
}

type pair[T any] struct {
	Left, Right T "\xc3("
}

type twin struct {
	A int "\xff"
}

func show(t reflect.Type) {
	for i := range t.NumField() {
		f := t.Field(i)
		fmt.Printf("%s %x %q\n", f.Name, string(f.Tag), f.Tag.Get("key"))
	}
}

func main() {
	show(reflect.TypeOf(record{}))
	show(reflect.TypeOf(pair[string]{}))
	plain := struct {
		A int "\xff"
	}{7}
	other := struct {
		A int "\xfe"
	}{7}
	show(reflect.TypeOf(plain))
	fmt.Printf("%T %T\n", plain, other)
	fmt.Println(any(plain) == any(other), any(plain) == any(struct {
		A int "\xff"
	}{7}))
	fmt.Println(twin(plain), twin(other), unsafe.Sizeof(record{}))
	made := reflect.StructOf([]reflect.StructField{{Name: "A", Type: reflect.TypeOf(0), Tag: "\xff"}})
	fmt.Println(made == reflect.TypeOf(plain), made == reflect.TypeOf(other), made.ConvertibleTo(reflect.TypeOf(twin{})))
	show(made)
}
