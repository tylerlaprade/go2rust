// An INI-style config parser: a labeled loop whose switch continues it,
// sections held in a map of a defined map type, and a tabwriter report.
package main

import (
	"bufio"
	"fmt"
	"os"
	"strings"
	"text/tabwriter"
	"unicode"
)

type Kind int

const (
	KString Kind = iota
	KInt
	KBool
	KList
)

func (k Kind) String() string {
	switch k {
	case KString:
		return "string"
	case KInt:
		return "int"
	case KBool:
		return "bool"
	case KList:
		return "list"
	}
	return fmt.Sprintf("Kind(%d)", int(k))
}

type Value struct {
	Kind Kind
	S    string
	I    int
	B    bool
	L    []string
}

func (v Value) String() string {
	switch v.Kind {
	case KInt:
		return fmt.Sprint(v.I)
	case KBool:
		return fmt.Sprint(v.B)
	case KList:
		return "[" + strings.Join(v.L, " ") + "]"
	}
	return fmt.Sprintf("%q", v.S)
}

type Section map[string]Value

type Config struct {
	order    []string
	sections map[string]Section
	warnings []string
}

func parseValue(raw string) Value {
	raw = strings.TrimSpace(raw)
	if raw == "true" || raw == "false" {
		return Value{Kind: KBool, B: raw == "true"}
	}
	if strings.HasPrefix(raw, "[") && strings.HasSuffix(raw, "]") {
		inner := raw[1 : len(raw)-1]
		var items []string
		for _, it := range strings.Split(inner, ",") {
			if it = strings.TrimSpace(it); it != "" {
				items = append(items, it)
			}
		}
		return Value{Kind: KList, L: items}
	}
	n, neg := 0, false
	digits := raw
	if strings.HasPrefix(digits, "-") {
		neg = true
		digits = digits[1:]
	}
	isNum := len(digits) > 0
	for _, r := range digits {
		if !unicode.IsDigit(r) {
			isNum = false
			break
		}
		n = n*10 + int(r-'0')
	}
	if isNum {
		if neg {
			n = -n
		}
		return Value{Kind: KInt, I: n}
	}
	return Value{Kind: KString, S: strings.Trim(raw, `"`)}
}

func Parse(src string) *Config {
	c := &Config{sections: map[string]Section{}}
	cur := ""
	sc := bufio.NewScanner(strings.NewReader(src))
	lineNo := 0
lines:
	for sc.Scan() {
		lineNo++
		line := strings.TrimSpace(sc.Text())
		switch {
		case line == "", strings.HasPrefix(line, "#"), strings.HasPrefix(line, ";"):
			continue lines
		case strings.HasPrefix(line, "["):
			end := strings.IndexByte(line, ']')
			if end < 0 {
				c.warnings = append(c.warnings, fmt.Sprintf("line %d: unterminated section", lineNo))
				continue
			}
			cur = strings.ToLower(line[1:end])
			if _, ok := c.sections[cur]; !ok {
				c.sections[cur] = Section{}
				c.order = append(c.order, cur)
			}
		default:
			key, val, ok := strings.Cut(line, "=")
			if !ok {
				c.warnings = append(c.warnings, fmt.Sprintf("line %d: missing '=' in %q", lineNo, line))
				break
			}
			key = strings.TrimSpace(key)
			for _, r := range key {
				if !(unicode.IsLetter(r) || unicode.IsDigit(r) || r == '_' || r == '.') {
					c.warnings = append(c.warnings, fmt.Sprintf("line %d: bad key %q", lineNo, key))
					continue lines
				}
			}
			if cur == "" {
				cur = "default"
				c.sections[cur] = Section{}
				c.order = append(c.order, cur)
			}
			c.sections[cur][key] = parseValue(val)
		}
	}
	return c
}

func (c *Config) Get(path string) (Value, bool) {
	sec, key, ok := strings.Cut(path, ".")
	if !ok {
		return Value{}, false
	}
	s, ok := c.sections[sec]
	if !ok {
		return Value{}, false
	}
	v, ok := s[key]
	return v, ok
}

func title(s string) string {
	rs := []rune(s)
	for i, r := range rs {
		if i == 0 || rs[i-1] == '_' {
			rs[i] = unicode.ToUpper(r)
		}
	}
	return strings.ReplaceAll(string(rs), "_", " ")
}

const src = `
name = "demo app"
# comment
[Server]
host = localhost
port = 8080
debug = true
tags = [web, api , , v2]
bad line here
[database]
max_conns = -12
dsn = "postgres://x"
we!rd = 1
[server]
timeout_secs = 30
[broken
`

func main() {
	c := Parse(src)
	w := tabwriter.NewWriter(os.Stdout, 0, 8, 2, ' ', 0)
	fmt.Fprintln(w, "SECTION\tKEY\tKIND\tVALUE")
	for _, name := range c.order {
		sec := c.sections[name]
		keys := make([]string, 0, len(sec))
		for k := range sec {
			keys = append(keys, k)
		}
		for i := 1; i < len(keys); i++ {
			for j := i; j > 0 && keys[j] < keys[j-1]; j-- {
				keys[j], keys[j-1] = keys[j-1], keys[j]
			}
		}
		for _, k := range keys {
			v := sec[k]
			fmt.Fprintf(w, "%s\t%s\t%v\t%v\n", title(name), title(k), v.Kind, v)
		}
	}
	w.Flush()
	for _, warn := range c.warnings {
		fmt.Println("warning:", warn)
	}
	for _, p := range []string{"server.port", "server.tags", "database.max_conns", "nope.x", "server"} {
		v, ok := c.Get(p)
		fmt.Printf("%-20s %-5v %v %d\n", p, ok, v, len(v.L))
	}
	fmt.Println(Kind(7), KList)
}
