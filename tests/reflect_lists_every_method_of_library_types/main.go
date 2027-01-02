package main

import (
	"bytes"
	"fmt"
	"reflect"
	"time"
)

func main() {
	n := 0
	for m := range reflect.TypeOf(time.Second).Methods() {
		fmt.Println(m.Name, m.Type)
		n++
	}
	fmt.Println(n)
	for m, v := range reflect.ValueOf(time.Minute).Methods() {
		if v.Type().NumIn() == 0 {
			fmt.Println(m.Name, v.Call(nil)[0])
		}
	}
	n = 0
	for range reflect.ValueOf(&bytes.Buffer{}).Methods() {
		n++
	}
	fmt.Println(n)
}
