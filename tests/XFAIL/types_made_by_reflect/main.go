// Types reflect makes at run time: a struct type from its fields, an
// array type from its element, their values made, set, printed, encoded
// and compared, as the standard library's reflect example does.
package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"reflect"
)

func main() {
	typ := reflect.StructOf([]reflect.StructField{
		{Name: "Height", Type: reflect.TypeOf(float64(0)), Tag: `json:"height"`},
		{Name: "Age", Type: reflect.TypeOf(int(0)), Tag: `json:"age"`},
	})
	fmt.Println(typ, typ.Size(), typ.NumField())

	v := reflect.New(typ).Elem()
	v.Field(0).SetFloat(0.4)
	v.Field(1).SetInt(2)
	s := v.Addr().Interface()

	w := new(bytes.Buffer)
	if err := json.NewEncoder(w).Encode(s); err != nil {
		panic(err)
	}
	fmt.Printf("value: %+v\n", s)
	fmt.Printf("json:  %s", w.Bytes())

	r := bytes.NewReader([]byte(`{"height":1.5,"age":10}`))
	if err := json.NewDecoder(r).Decode(s); err != nil {
		panic(err)
	}
	fmt.Printf("value: %+v\n", s)

	a, b := v.Interface(), reflect.New(typ).Elem().Interface()
	fmt.Println(a == a, a == b, fmt.Sprint(a))

	arr := reflect.ArrayOf(3, reflect.TypeOf(""))
	av := reflect.New(arr).Elem()
	av.Index(1).SetString("mid")
	fmt.Printf("%v %q %d\n", arr, av.Interface(), av.Len())

	m := map[any]int{a: 1}
	m[v.Interface()]++
	fmt.Println(len(m), m[a])
}
