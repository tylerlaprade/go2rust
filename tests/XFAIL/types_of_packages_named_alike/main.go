package main

import (
	"bytes"
	"context"
	"encoding/gob"
	"encoding/json"
	"fmt"
	"reflect"

	a "example.com/id/a/util"
	b "example.com/id/b/util"
	"example.com/id/util"
)

func which(v any) string {
	switch v.(type) {
	case a.T:
		return "a.T"
	case b.T:
		return "b.T"
	case util.T:
		return "util.T"
	case a.Pair[int]:
		return "a.Pair"
	case b.Pair[int]:
		return "b.Pair"
	case []a.T:
		return "[]a.T"
	case []b.T:
		return "[]b.T"
	case map[a.T]b.T:
		return "map a b"
	case map[b.T]a.T:
		return "map b a"
	}
	return "none"
}

func main() {
	all := []any{a.T{1}, b.T{1}, util.T{1}, a.Pair[int]{1, 2}, b.Pair[int]{1, 2}, []a.T{}, []b.T{}, map[a.T]b.T{}, map[b.T]a.T{}}
	for _, v := range all {
		t := reflect.TypeOf(v)
		fmt.Printf("%s %T %s %q %+v\n", which(v), v, t, t.PkgPath(), v)
	}
	fmt.Println(any(a.T{1}) == any(b.T{1}), a.Key == b.Key, reflect.TypeOf(a.T{}) == reflect.TypeOf(b.T{}))
	fmt.Println(a.Reveal(a.T{}), a.Reveal(b.T{}), b.Reveal(b.T{}), util.Reveal(a.T{}))
	m := map[any]int{a.T{1}: 1, b.T{1}: 2, util.T{1}: 3, a.Key: 4, b.Key: 5}
	fmt.Println(len(m), m[a.T{1}], m[b.T{1}], m[util.T{1}], m[a.Key], m[b.Key])
	ctx := context.WithValue(context.WithValue(context.Background(), a.Key, "a"), b.Key, "b")
	fmt.Println(ctx.Value(a.Key), ctx.Value(b.Key), ctx.Value(util.Key))
	fmt.Print(a.Data, b.Data, util.Data)
	fmt.Println(a.Err, b.Err, *a.Flag, *b.Flag, *util.Flag, a.Order, b.Order)
	gob.Register(a.T{})
	gob.Register(b.T{})
	var buf bytes.Buffer
	in := []any{a.T{7}, b.T{8}}
	fmt.Println(gob.NewEncoder(&buf).Encode(&in), bytes.Contains(buf.Bytes(), []byte("example.com/id/b/util.T")))
	var out []any
	fmt.Println(gob.NewDecoder(&buf).Decode(&out), which(out[0]), which(out[1]))
	j, err := json.Marshal([]any{a.T{1}, b.Pair[string]{"x", "y"}})
	fmt.Println(string(j), err)
	func() {
		defer func() { fmt.Println(recover()) }()
		_ = any(a.T{}).(b.T)
	}()
	func() {
		defer func() { fmt.Println(recover()) }()
		_ = any(a.T{}).(b.Secret)
	}()
}
