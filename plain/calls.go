package plain

import (
	"strings"

	"go2rust/rules"
)

var calls = map[string]func(args []*node) []*node{
	"fmt::Println": func(args []*node) []*node { return printed("println!", args) },
	"fmt::Printf": func(args []*node) []*node {
		return patterned(args, func(format string, values []*node) []*node {
			if line, ends := strings.CutSuffix(format, "\n"); ends {
				return macro("println!", line, values)
			}
			if format == "" {
				return nil
			}
			return code("gort")
		})
	},
	"fmt::Sprintf": func(args []*node) []*node {
		return patterned(args, func(format string, values []*node) []*node {
			if format == "" {
				return emptyText(`""`)
			}
			return macro("format!", format, values)
		})
	},
	"math::Sqrt":         method("sqrt", "f64"),
	"math::Abs":          method("abs", "f64"),
	"math::Floor":        method("floor", "f64"),
	"math::Ceil":         method("ceil", "f64"),
	"math::Trunc":        method("trunc", "f64"),
	"strconv::Itoa":      method("to_string", "isize"),
	"strings::Contains":  asks("contains"),
	"strings::HasPrefix": asks("starts_with"),
	"strings::HasSuffix": asks("ends_with"),
	"strings::TrimSpace": func(args []*node) []*node {
		return code("$.trim().to_string()", atom(borrow(args)))
	},
}

func method(name, of string) func([]*node) []*node {
	return func(args []*node) []*node {
		return code("$."+name+"()", atom(typed(args, of)))
	}
}

func asks(name string) func([]*node) []*node {
	return func(args []*node) []*node {
		both := split(args)
		return code("$."+name+"($)", atom(borrow(both[0])), key(both[1]))
	}
}

func emptyText(value string) []*node {
	return []*node{{text: `""`, literal: true, value: value}}
}

func macro(name, format string, values []*node) []*node {
	if format == "" {
		return code(name + "()")
	}
	return code(name+"($$)", []*node{{text: rules.TextLiteral(format)}}, values)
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
		if value, written := writtenOut(x); written {
			text, _ := textOf(value)
			format = append(format, braced(text))
			continue
		}
		format = append(format, "{}")
		values = append(values, code(", $", borrow(x))...)
	}
	return macro(name, strings.Join(format, " "), values)
}

var braced = strings.NewReplacer("{", "{{", "}", "}}").Replace

func patterned(args []*node, written func(format string, values []*node) []*node) []*node {
	parts := split(args)
	text, known := textOf(valueOf(parts[0]))
	if !known {
		return code("gort")
	}
	var values []*node
	for _, x := range listed(parts[1]) {
		values = append(values, code(", $", borrow(bare(x)))...)
	}
	var b strings.Builder
	for {
		before, _, found := strings.Cut(text, "%")
		b.WriteString(braced(before))
		if !found {
			return written(b.String(), values)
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
