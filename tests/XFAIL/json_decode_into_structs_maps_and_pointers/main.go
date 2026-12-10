package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"io"
	"reflect"
)

// encoding/json, translated from source, decodes through reflect: New,
// MakeMap, SetMapIndex, Grow, SetZero, Overflow*, and Addr.

type Module struct {
	Path    string
	Version string
	Main    bool
}

type Package struct {
	Dir        string
	ImportPath string
	GoFiles    []string
	ImportMap  map[string]string
	Module     *Module
	DepsErrors []*struct{ Err string }
	Count      int
	Ratio      float64
	Extra      any
	Raw        json.RawMessage
}

func main() {
	src := `{"Dir":"/x","ImportPath":"a/b","GoFiles":["a.go","b.go"],"ImportMap":{"x":"y"},
"Module":{"Path":"a","Main":true},"DepsErrors":[{"Err":"e1"},null],"Count":3,"Ratio":0.5,
"Extra":{"k":[1,"s",null,true]},"Raw":[1, 2]}
{"Dir":"/y","ImportPath":"c","Count":-1}`
	dec := json.NewDecoder(bytes.NewBufferString(src))
	for {
		var p Package
		if err := dec.Decode(&p); err == io.EOF {
			break
		} else if err != nil {
			fmt.Println("error:", err)
			return
		}
		fmt.Printf("%q %q %q %v %d %v %v %s\n", p.Dir, p.ImportPath, p.GoFiles, p.ImportMap, p.Count, p.Ratio, p.Extra, p.Raw)
		if p.Module != nil {
			fmt.Printf("%+v\n", *p.Module)
		}
		for _, e := range p.DepsErrors {
			fmt.Println(e == nil, e != nil && e.Err == "e1")
		}
	}
	var m map[string]int
	fmt.Println(json.Unmarshal([]byte(`{"a":1,"b":2}`), &m), m)
	var small struct{ N int8 }
	fmt.Println(json.Unmarshal([]byte(`{"N":300}`), &small))
	fmt.Println(json.Valid([]byte(`{"a":[1,2]}`)), json.Valid([]byte(`{`)))
	v := reflect.ValueOf(&m).Elem()
	v.SetMapIndex(reflect.ValueOf("c"), reflect.ValueOf(3))
	v.SetMapIndex(reflect.ValueOf("a"), reflect.Value{})
	fmt.Println(m, reflect.ValueOf(1).Equal(reflect.ValueOf(1)), reflect.ValueOf(1).Equal(reflect.ValueOf(int8(1))))
	n := reflect.New(reflect.TypeOf(0))
	n.Elem().SetInt(7)
	fmt.Println(*n.Interface().(*int), reflect.PointerTo(reflect.TypeOf(m)))
	s := reflect.ValueOf(&[]int{1, 2}).Elem()
	s.Grow(10)
	fmt.Println(s.Len(), s.Cap() >= 12, s.Index(1))
	s.SetZero()
	fmt.Println(s.IsNil())
}
