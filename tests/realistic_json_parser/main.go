// A recursive descent JSON parser: runes, positions in a custom error
// type, \u escapes through strconv, results forwarded as (any, error)
// from the object, array, string and number parsers, and a type switch that
// renders maps with sorted keys.
package main

import (
	"fmt"
	"sort"
	"strconv"
	"strings"
	"unicode"
)

type SyntaxError struct {
	Pos int
	Msg string
}

func (e *SyntaxError) Error() string { return fmt.Sprintf("at %d: %s", e.Pos, e.Msg) }

type parser struct {
	src []rune
	pos int
}

func (p *parser) peek() rune {
	if p.pos >= len(p.src) {
		return 0
	}
	return p.src[p.pos]
}

func (p *parser) skip() {
	for p.pos < len(p.src) && unicode.IsSpace(p.src[p.pos]) {
		p.pos++
	}
}

func (p *parser) fail(format string, args ...any) error {
	return &SyntaxError{p.pos, fmt.Sprintf(format, args...)}
}

func (p *parser) value() (any, error) {
	p.skip()
	switch r := p.peek(); {
	case r == '{':
		return p.object()
	case r == '[':
		return p.array()
	case r == '"':
		return p.str()
	case r == '-' || unicode.IsDigit(r):
		return p.number()
	case strings.HasPrefix(string(p.src[p.pos:]), "true"):
		p.pos += 4
		return true, nil
	case strings.HasPrefix(string(p.src[p.pos:]), "false"):
		p.pos += 5
		return false, nil
	case strings.HasPrefix(string(p.src[p.pos:]), "null"):
		p.pos += 4
		return nil, nil
	case r == 0:
		return nil, p.fail("unexpected end")
	default:
		return nil, p.fail("unexpected %q", r)
	}
}

func (p *parser) str() (string, error) {
	p.pos++
	var b strings.Builder
	for {
		if p.pos >= len(p.src) {
			return "", p.fail("unterminated string")
		}
		r := p.src[p.pos]
		p.pos++
		switch r {
		case '"':
			return b.String(), nil
		case '\\':
			if p.pos >= len(p.src) {
				return "", p.fail("bad escape")
			}
			esc := p.src[p.pos]
			p.pos++
			switch esc {
			case 'n':
				b.WriteRune('\n')
			case 't':
				b.WriteRune('\t')
			case 'u':
				if p.pos+4 > len(p.src) {
					return "", p.fail("short unicode escape")
				}
				n, err := strconv.ParseUint(string(p.src[p.pos:p.pos+4]), 16, 32)
				if err != nil {
					return "", p.fail("bad unicode escape: %v", err)
				}
				b.WriteRune(rune(n))
				p.pos += 4
			default:
				b.WriteRune(esc)
			}
		default:
			b.WriteRune(r)
		}
	}
}

func (p *parser) number() (float64, error) {
	start := p.pos
	for p.pos < len(p.src) && strings.ContainsRune("+-.eE0123456789", p.src[p.pos]) {
		p.pos++
	}
	f, err := strconv.ParseFloat(string(p.src[start:p.pos]), 64)
	if err != nil {
		return 0, &SyntaxError{start, err.Error()}
	}
	return f, nil
}

func (p *parser) array() ([]any, error) {
	p.pos++
	out := []any{}
	for {
		p.skip()
		if p.peek() == ']' {
			p.pos++
			return out, nil
		}
		if len(out) > 0 {
			if p.peek() != ',' {
				return nil, p.fail("expected ','")
			}
			p.pos++
		}
		v, err := p.value()
		if err != nil {
			return nil, err
		}
		out = append(out, v)
	}
}

func (p *parser) object() (map[string]any, error) {
	p.pos++
	out := map[string]any{}
	for {
		p.skip()
		if p.peek() == '}' {
			p.pos++
			return out, nil
		}
		if len(out) > 0 {
			if p.peek() != ',' {
				return nil, p.fail("expected ',' in object")
			}
			p.pos++
			p.skip()
		}
		if p.peek() != '"' {
			return nil, p.fail("expected key")
		}
		k, err := p.str()
		if err != nil {
			return nil, err
		}
		p.skip()
		if p.peek() != ':' {
			return nil, p.fail("expected ':'")
		}
		p.pos++
		v, err := p.value()
		if err != nil {
			return nil, err
		}
		out[k] = v
	}
}

func render(v any, indent string) string {
	switch x := v.(type) {
	case nil:
		return "null"
	case bool:
		return strconv.FormatBool(x)
	case float64:
		if x == float64(int64(x)) {
			return strconv.FormatInt(int64(x), 10)
		}
		return strconv.FormatFloat(x, 'g', -1, 64)
	case string:
		return strconv.Quote(x)
	case []any:
		parts := make([]string, len(x))
		for i, e := range x {
			parts[i] = render(e, indent+"  ")
		}
		return "[" + strings.Join(parts, ", ") + "]"
	case map[string]any:
		keys := make([]string, 0, len(x))
		for k := range x {
			keys = append(keys, k)
		}
		sort.Strings(keys)
		var b strings.Builder
		b.WriteString("{\n")
		for _, k := range keys {
			fmt.Fprintf(&b, "%s  %q: %s\n", indent, k, render(x[k], indent+"  "))
		}
		b.WriteString(indent + "}")
		return b.String()
	default:
		return fmt.Sprintf("<%T>", x)
	}
}

func sum(v any) (total float64) {
	switch x := v.(type) {
	case float64:
		total += x
	case []any:
		for _, e := range x {
			total += sum(e)
		}
	case map[string]any:
		for _, e := range x {
			total += sum(e)
		}
	}
	return
}

func main() {
	inputs := []string{
		`{"name": "widget", "tags": ["a", "b\n", "é"], "price": 12.5, "stock": 3, "meta": {"ok": true, "none": null}}`,
		`[1, 2, [3, 4.25], {"x": -1e2}]`,
		`{"a": 1 "b": 2}`,
		`[1, 2`,
		`"unterminated`,
		`{"bad": 1.2.3}`,
		`  @`,
	}
	for _, in := range inputs {
		p := &parser{src: []rune(in)}
		v, err := p.value()
		if err != nil {
			var se *SyntaxError
			if e, ok := err.(*SyntaxError); ok {
				se = e
			}
			fmt.Printf("error: %v (pos %d, %T)\n", err, se.Pos, err)
			continue
		}
		fmt.Println(render(v, ""))
		fmt.Printf("sum=%g type=%T\n", sum(v), v)
	}
}
