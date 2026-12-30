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
		text, value := shown(x)
		format = append(format, text)
		values = append(values, value...)
	}
	return macro(name, strings.Join(format, " "), values)
}

func shown(x []*node) (string, []*node) {
	x = bare(x)
	if value, written := writtenOut(x); written {
		text, _ := textOf(value)
		return braced(text), nil
	}
	if len(x) == 1 && (x[0].text == "true" || x[0].text == "false") {
		return x[0].text, nil
	}
	x = borrow(x)
	if n := len(x) - 4; n >= 0 && chainStart(x) == 0 && matches(x[n+1:], ".", "to_string", "(") {
		x = x[:n+1]
	}
	return "{}", code(", $", x)
}

var braced = strings.NewReplacer("{", "{{", "}", "}}").Replace

func patterned(all []*node, written func(format string, values []*node) []*node) []*node {
	parts := split(all)
	text, known := textOf(valueOf(parts[0]))
	if !known {
		return code("gort")
	}
	var values []*node
	args := listed(parts[1])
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
		form := shape(m[1], m[2], m[3])
		if m[3] != "" {
			x := args[0]
			args = args[1:]
			if form == "{}" {
				made, value := shown(x)
				b.WriteString(made)
				values = append(values, value...)
				continue
			}
			values = append(values, code(", $", borrow(bare(x)))...)
		}
		b.WriteString(form)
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
