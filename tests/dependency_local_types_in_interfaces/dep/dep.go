package dep

import "fmt"

// Show and Same get values of types this package cannot name.
func Show(v any) string { return fmt.Sprintf("%v|%T", v, v) }

func Same(a, b any) bool { return a == b }

// The rest return values of types the caller cannot name.

func Weight() any {
	type Wmode int
	return Wmode(3)
}

func Mixed() []any {
	type Label string
	type Flag bool
	type Ratio float64
	type Count uint8
	return []any{Label("lab"), Flag(true), Ratio(1.5), Count(7)}
}

func Keep(v any) []any {
	xs := []any{}
	return append(xs, v)
}

func Convert() any {
	type unit uint
	return any(unit(5))
}

type names []string

func Values() map[string]any {
	type level int
	return map[string]any{"names": names{"a", "b"}, "level": level(2)}
}

type Holder struct{ V any }

func Hold() Holder {
	type tag string
	return Holder{V: tag("t")}
}
