// A switch on an interface{} value with a nil case: the case matches the
// nil a []any element, a ...any argument or a map of any holds, as well as
// a nil variable, and the other cases compare the dynamic value.
package main

import "fmt"

type Code int

func kind(v any) string {
	switch v {
	case nil:
		return "nil"
	case 1, 2:
		return "small int"
	case "abc":
		return "abc"
	case Code(7):
		return "code 7"
	case 3.5:
		return "float"
	case true:
		return "yes"
	}
	return fmt.Sprintf("other %v", v)
}

func kinds(vals ...any) []string {
	var out []string
	for _, v := range vals {
		out = append(out, kind(v))
	}
	return out
}

func main() {
	for _, v := range []any{nil, 1, 2, "abc", "x", Code(7), 7, 3.5, true, false} {
		fmt.Println(kind(v))
	}
	fmt.Println(kinds(nil, "abc", nil, 2))
	fields := map[string]any{"name": "abc", "parent": nil}
	fmt.Println(kind(fields["name"]), kind(fields["parent"]), kind(fields["missing"]))
	var unset any
	fmt.Println(kind(unset))
	var e error
	switch e {
	case nil:
		fmt.Println("no error")
	}
}
