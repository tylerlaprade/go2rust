package plain

import (
	"strings"
)

var calls = map[string]func(args []*node) []*node{
	"fmt::Println": func(args []*node) []*node { return printed("println!", args) },
	"fmt::Printf": func(args []*node) []*node {
		format, values := patterned(args)
		if line, ends := strings.CutSuffix(format, `\n`); ends {
			return macro("println!", line, values)
		}
		return macro("print!", format, values)
	},
	"fmt::Sprintf": func(args []*node) []*node {
		format, values := patterned(args)
		return macro("format!", format, values)
	},
	"math::Sqrt":         method("sqrt"),
	"math::Abs":          method("abs"),
	"math::Floor":        method("floor"),
	"math::Ceil":         method("ceil"),
	"math::Trunc":        method("trunc"),
	"strconv::Itoa":      method("to_string"),
	"strings::Contains":  asks("contains"),
	"strings::HasPrefix": asks("starts_with"),
	"strings::HasSuffix": asks("ends_with"),
	"strings::TrimSpace": func(args []*node) []*node {
		return code("$.trim().to_string()", atom(borrow(args)))
	},
}

func method(name string) func([]*node) []*node {
	return func(args []*node) []*node { return code("$."+name+"()", atom(args)) }
}

func asks(name string) func([]*node) []*node {
	return func(args []*node) []*node {
		both := split(args)
		return code("$."+name+"($)", atom(borrow(both[0])), key(both[1]))
	}
}

func macro(name, format string, values []*node) []*node {
	if format == "" && len(values) == 0 {
		return code(name + "()")
	}
	return code(name+"($$)", []*node{{text: `"` + format + `"`}}, values)
}

func listed(args []*node) [][]*node {
	if matches(args, "args", "!", "[") {
		return split(args[2].kids)
	}
	return nil
}

func printed(name string, args []*node) []*node {
	var format []string
	var values []*node
	for _, x := range listed(args) {
		x = bare(x)
		if n, fixed := plainNumber(x); fixed {
			format = append(format, n)
			continue
		}
		if isLiteral(x) && strings.HasPrefix(x[0].text, `"`) {
			format = append(format, escaped(x[0].text[1:len(x[0].text)-1]))
			continue
		}
		format = append(format, "{}")
		values = append(values, code(", $", borrow(x))...)
	}
	return macro(name, strings.Join(format, " "), values)
}

func escaped(text string) string {
	var b strings.Builder
	for i := 0; i < len(text); i++ {
		switch c := text[i]; {
		case strings.HasPrefix(text[i:], `\u{`):
			end := i + strings.IndexByte(text[i:], '}') + 1
			b.WriteString(text[i:end])
			i = end - 1
		case c == '\\':
			b.WriteString(text[i : i+2])
			i++
		case c == '{' || c == '}':
			b.WriteString(string(c) + string(c))
		default:
			b.WriteByte(c)
		}
	}
	return b.String()
}

func patterned(args []*node) (string, []*node) {
	parts := split(args)
	text := escaped(parts[0][0].text[1 : len(parts[0][0].text)-1])
	var values []*node
	for _, x := range listed(parts[1]) {
		values = append(values, code(", $", borrow(bare(x)))...)
	}
	var b strings.Builder
	for {
		before, _, found := strings.Cut(text, "%")
		b.WriteString(before)
		if !found {
			return b.String(), values
		}
		text = text[len(before):]
		m := verb.FindStringSubmatch(text)
		text = text[len(m[0]):]
		b.WriteString(shape(m[1], m[2], m[3]))
	}
}

func shape(flag, width, verb string) string {
	switch {
	case verb == "":
		return "%"
	case flag == "-" && width != "":
		return "{:<" + width + "}"
	case flag == "+" || flag == "0" || flag == "+0":
		return "{:" + strings.TrimSuffix(flag, "0") + strings.Repeat("0", min(len(width), strings.Count(flag, "0"))) + width + "}"
	case width != "" && verb != "d":
		return "{:>" + width + "}"
	case width != "":
		return "{:" + width + "}"
	}
	return "{}"
}
