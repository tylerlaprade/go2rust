package main

import "fmt"

type point struct{ X, Y int }

// The case struct{ A int } comes before any literal of the type.
func describe(v any) string {
	switch t := v.(type) {
	case int:
		return fmt.Sprintf("int %d", t)
	case struct{ A int }:
		return fmt.Sprintf("anon A=%d", t.A)
	case point:
		return fmt.Sprintf("point %v", t)
	default:
		return fmt.Sprintf("other %v", t)
	}
}

func label(v any) string {
	if s, ok := v.(struct{ Label string }); ok {
		return "label " + s.Label
	}
	return "no label"
}

func main() {
	vals := []any{1, struct{}{}, struct{ A int }{2}, point{3, 4}, struct{ Label string }{"x"}}
	for _, v := range vals {
		fmt.Printf("%-16s %-22T %s\n", describe(v), v, label(v))
	}

	cfg := struct {
		Name  string
		Ports []int
	}{"svc", []int{80, 443}}
	fmt.Printf("%v %+v\n", cfg, cfg)
	var x any = cfg
	y := x
	fmt.Printf("%v %T\n", y, y)

	m := map[string]any{"pos": struct{ X, Y float64 }{1.5, -2}}
	for k, v := range m {
		fmt.Printf("%s %v %T\n", k, v, v)
	}
	copied := append([]any(nil), vals...)
	copied[2] = struct{ A int }{9}
	fmt.Println(vals[2], copied[2])
}
