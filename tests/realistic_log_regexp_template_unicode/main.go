package main

import (
	"bufio"
	"bytes"
	"fmt"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"text/template"
	"unicode"
	"unicode/utf8"
)

const logText = `2026-12-01 10:15:02 INFO  [auth] user=alice action=login ip=10.0.0.5
2026-12-01 10:15:09 WARN  [auth] user=bob action=login ip=10.0.0.9 reason="bad password"
2026-12-01 10:16:44 ERROR [db] query="SELECT * FROM t" took=1532ms
2026-12-01 10:17:00 INFO  [auth] user=alice action=logout
malformed line here
2026-12-01 10:18:30 INFO  [api] path=/v1/items status=200 took=12ms
2026-12-01 10:18:31 INFO  [api] path=/v1/items/7 status=404 took=3ms
2026-12-01 10:19:12 ERROR [api] path=/v1/orders status=500 took=250ms`

var lineRE = regexp.MustCompile(`^(\d{4}-\d{2}-\d{2}) (\d{2}:\d{2}:\d{2}) (\w+)\s+\[(\w+)\] (.*)$`)
var kvRE = regexp.MustCompile(`(\w+)=("[^"]*"|\S+)`)

type Entry struct {
	Date, Time, Level, Component string
	Fields                       map[string]string
}

func parse(sc *bufio.Scanner) ([]Entry, []int) {
	var out []Entry
	var bad []int
	for n := 1; sc.Scan(); n++ {
		m := lineRE.FindStringSubmatch(sc.Text())
		if m == nil {
			bad = append(bad, n)
			continue
		}
		e := Entry{Date: m[1], Time: m[2], Level: m[3], Component: m[4], Fields: map[string]string{}}
		for _, kv := range kvRE.FindAllStringSubmatch(m[5], -1) {
			v := kv[2]
			if uq, err := strconv.Unquote(v); err == nil {
				v = uq
			}
			e.Fields[kv[1]] = v
		}
		out = append(out, e)
	}
	return out, bad
}

func wordFreq(s string) map[string]int {
	f := map[string]int{}
	words := strings.FieldsFunc(s, func(r rune) bool { return !unicode.IsLetter(r) && r != '\'' })
	for _, w := range words {
		f[strings.ToLower(w)]++
	}
	return f
}

const report = `{{define "row"}}{{printf "%-6s" .Level}} {{.Component | upper}} {{len .Fields}} fields{{end -}}
Report for {{.Date}}: {{len .Entries}} entries
{{range $i, $e := .Entries}}{{if ge $i 3}}{{break}}{{end}}{{$i}}. {{template "row" $e}}
{{end}}{{with .Errors}}errors: {{join . ", "}}{{else}}no errors{{end}}
{{- /* trailing comment */ -}}
`

func main() {
	sc := bufio.NewScanner(strings.NewReader(logText))
	entries, bad := parse(sc)
	fmt.Printf("%d entries, bad lines %v\n", len(entries), bad)
	levels := map[string]int{}
	var slow []string
	for _, e := range entries {
		levels[e.Level]++
		if t, ok := e.Fields["took"]; ok {
			ms, err := strconv.Atoi(strings.TrimSuffix(t, "ms"))
			if err == nil && ms > 100 {
				slow = append(slow, fmt.Sprintf("%s@%s(%dms)", e.Component, e.Time, ms))
			}
		}
	}
	fmt.Println(levels, slow)
	fmt.Printf("%q\n", entries[1].Fields)
	fmt.Println(entries[2].Fields["query"], "|", entries[1].Fields["reason"])

	funcs := template.FuncMap{"upper": strings.ToUpper, "join": strings.Join}
	t := template.Must(template.New("r").Funcs(funcs).Parse(report))
	var errs []string
	for _, e := range entries {
		if e.Level == "ERROR" {
			errs = append(errs, e.Component)
		}
	}
	var buf bytes.Buffer
	if err := t.Execute(&buf, map[string]any{"Date": entries[0].Date, "Entries": entries, "Errors": errs}); err != nil {
		fmt.Println("template error:", err)
	}
	fmt.Print(buf.String())
	fmt.Println("---")

	text := "It's a truth universally acknowledged, that a single man in possession of a good fortune, must be in want of a wife. A WIFE!"
	f := wordFreq(text)
	keys := make([]string, 0, len(f))
	for k := range f {
		keys = append(keys, k)
	}
	sort.Slice(keys, func(i, j int) bool {
		if f[keys[i]] != f[keys[j]] {
			return f[keys[i]] > f[keys[j]]
		}
		return keys[i] < keys[j]
	})
	fmt.Println(keys[:6])

	s := "Grüße, 世界! 🌍"
	fmt.Println(len(s), utf8.RuneCountInString(s), strings.ToUpper(s), strings.Title("hello world"))
	for i, r := range s {
		if r > 127 {
			fmt.Printf("%d:%c(%U,%d bytes) ", i, r, r, utf8.RuneLen(r))
		}
	}
	fmt.Println()
	fmt.Printf("%x\n% x\n%X\n%q\n%+q\n", s[:5], s[:5], []byte("hi"), s, s)
	bad8 := string([]byte{0x66, 0xff, 0x6f})
	fmt.Printf("%q %v %d\n", bad8, utf8.ValidString(bad8), []rune(bad8))

	re := regexp.MustCompile(`(?i)(\w+)@(\w+)\.com`)
	in := "Contact: Alice@Example.com, bob@test.com; nobody@nowhere.org"
	fmt.Println(re.FindAllString(in, -1))
	fmt.Println(re.ReplaceAllString(in, "<$2:$1>"))
	fmt.Println(re.ReplaceAllStringFunc(in, strings.ToLower))
	fmt.Println(re.SubexpNames(), re.NumSubexp(), re.MatchString("x@y.COM"))
	parts := regexp.MustCompile(`\s*[,;]\s*`).Split("a , b;c ;  d", -1)
	fmt.Printf("%q\n", parts)

	var sb strings.Builder
	w := bufio.NewWriter(&sb)
	fmt.Fprintf(w, "%08b|%o|%#x|%#o|% d|%5.1f%%", 13, 64, 3054, 8, 42, 99.44)
	w.Flush()
	fmt.Println(sb.String())
	fmt.Println(strings.EqualFold("Straße", "STRASSE"), strings.EqualFold("Go", "GO"))
	r := strings.NewReplacer("<", "&lt;", ">", "&gt;", "&", "&amp;")
	fmt.Println(r.Replace("a<b && c>d"))
	fmt.Println(strings.Map(func(r rune) rune {
		if unicode.IsDigit(r) {
			return -1
		}
		return unicode.ToUpper(r)
	}, "a1b2c3"))
	q := strconv.Quote("tab\there \"quoted\" ☺\x00")
	fmt.Println(q, strconv.QuoteToASCII("☺"), strconv.QuoteRune('\n'))
	b, err := strconv.ParseBool("maybe")
	fmt.Println(b, err)
	n, err := strconv.ParseInt("7fffffffffffffff0", 16, 64)
	fmt.Println(n, err)
	u, _ := strconv.ParseUint("ff", 16, 8)
	fmt.Println(u, strconv.Itoa(-45), strconv.FormatInt(-255, 2), strconv.AppendQuote([]byte("x="), "y"))
}
