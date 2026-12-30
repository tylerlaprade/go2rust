package plain

import (
	"regexp"
	"slices"
	"strings"

	"go2rust/rules"
)

type swaps struct {
	maps bool
}

func (s *swaps) all(list []*node) []*node {
	list = unqualified(list)
	for _, n := range list {
		n.kids = s.all(n.kids)
	}
	var out []*node
	for i := 0; i < len(list); {
		if made, used := s.start(list[i:]); used > 0 {
			if len(made) > 0 {
				made[0].space = list[i].space
			}
			out = append(out, made...)
			i += used
			continue
		}
		if made, used := s.after(out, list[i:]); used > 0 {
			out = made
			i += used
			continue
		}
		out = append(out, list[i])
		i++
	}
	return loosened(texts(out))
}

func unqualified(list []*node) []*node {
	var out []*node
	for i := 0; i < len(list); i++ {
		if matches(list[i:], "gort", "::", "Slice") || matches(list[i:], "gort", "::", "Map") {
			list[i+2].space = list[i].space
			i += 2
		}
		if made, used := unit(list[i:]); used > 0 {
			out = append(out, made...)
			i += used - 1
			continue
		}
		out = append(out, list[i])
	}
	return out
}

func unit(list []*node) ([]*node, int) {
	used := 1
	switch {
	case matches(list, "->", "Empty"):
		return nil, 2
	case matches(list, "Empty", "{"):
		used = 2
	case matches(list, "Empty", "::", "zero", "("):
		used = 4
	case !matches(list, "Empty"):
		return nil, 0
	}
	made := code("()")
	made[0].space = list[0].space
	return made, used
}

func (s *swaps) start(list []*node) ([]*node, int) {
	switch {
	case matches(list, "", ".", "into", "(") && isText(list[0]):
		list[0].literal, list[0].value = true, list[3].value
		return list[:1], 4
	case matches(list, "nil", "("):
		return code("Vec::new()"), 2
	case matches(list, "GoString", "::", "lit", "("):
		text := list[3].kids[0]
		text.literal, text.value = true, list[3].value
		return list[3].kids, 4
	case matches(list, "GoString", "::", "new", "("):
		return emptyText(list[3].value), 4
	case matches(list, "GoString"):
		return code("String"), 1
	case matches(list, "const", "", ":", "GoString", "=", "GoString", "::", "lit", "("):
		return code("const $: &str = $", list[1:2], list[8].kids), 9
	case matches(list, "go_index", "("):
		return position(split(list[1].kids)[0]), 2
	case matches(list, "go_div", "("), matches(list, "go_rem", "("):
		return divided(list[0].text == "go_div", list[1]), 2
	case matches(list, "go_shl", "("):
		by := split(list[1].kids)
		return looseCode("$ << $", operand(by[0]), operand(by[1])), 2
	case matches(list, "go_shr", "("):
		by := split(list[1].kids)
		return looseCode("$ >> $", operand(by[0]), operand(by[1])), 2
	case matches(list, "[") && (matches(list[0].kids, `""`, ";") || matches(list[0].kids, "", "::", "default", "(", ";")):
		n := len(list[0].kids)
		return code("std::array::from_fn::<_, $, _>(|_| $)", list[0].kids[n-1:], list[0].kids[:n-2]), 1
	case matches(list, "unreachable", "!", "("):
		return code("unreachable!()"), 3
	case matches(list, "Slice", "::", "from", "("):
		return list[3].kids, 4
	case matches(list, "Slice", "::", "nil", "("):
		return code("Vec::new()"), 4
	case matches(list, "Slice", "::", "<"):
		return madeList(list)
	case matches(list, "", "=", "", ".", "append", "(") && list[0].text == list[2].text:
		return grown(list[0], list[5].kids[1].kids), 6
	case matches(list, "set", "!", "("):
		return put(list[2]), 3
	case matches(list, "Slice"):
		return code("Vec"), 1
	case matches(list, "Map", "::", "from", "(") && matches(list[3].kids, "vec", "!", "["):
		s.maps = true
		return code("HashMap::from($)", list[3].kids[2:]), 4
	case matches(list, "Map"):
		s.maps = true
		return code("HashMap"), 1
	case matches(list, "Zero", "::", "zero", "("):
		return code("Default::default()"), 4
	case matches(list, "", "::", "zero", "(") && isWord(list[0]):
		return code("$::default()", list[:1]), 4
	case matches(list, "<") && len(list) > 1 && list[1].text != "_":
		return zero(list)
	case matches(list, "get", "!", "("):
		return read(list[2]), 3
	case matches(list, "", "::", "", "(") && calls[list[0].text+"::"+list[2].text] != nil:
		made := calls[list[0].text+"::"+list[2].text](list[3].kids)
		if len(made) == 0 && matches(list[4:], ";") {
			return nil, 5
		}
		return made, 4
	case matches(list, "math", "::", ""):
		return limit(list[2].text), 3
	case matches(list, "#", "[") && matches(list[1].kids, "derive"):
		return derived(list)
	}
	return nil, 0
}

func divided(quotient bool, args *node) []*node {
	by := split(args.kids)
	of, method := "/", "wrapping_div"
	if !quotient {
		of, method = "%", "wrapping_rem"
	}
	if n := valueOf(by[1]); args.divides || n != "" && n != "0" || valueOf(by[0]) != "" || isNumber(by[0]) && !isLowest(by[0], args.of) {
		return looseCode("$ "+of+" $", operand(by[0]), operand(by[1]))
	}
	return code("$."+method+"($)", atom(typed(by[0], args.of)), by[1])
}

func looseCode(pattern string, holes ...[]*node) []*node {
	return []*node{{space: " ", text: "(", kids: code(pattern, holes...), end: ")", loose: true}}
}

func position(at []*node) []*node {
	if n, written := writtenOut(at); written {
		return []*node{{text: n, index: true}}
	}
	made := code("$ as usize", atom(typed(bare(at), "isize")))
	made[len(made)-1].index = true
	return made
}

func zero(list []*node) ([]*node, int) {
	as := slices.IndexFunc(list, func(n *node) bool { return n.text == "as" || n.text == "=" })
	if as < 1 || !matches(list[as:], "as", "Zero", ">", "::", "zero", "(") {
		return nil, 0
	}
	return zeroOf(list[1:as]), as + 6
}

func zeroOf(t []*node) []*node {
	if matches(t, "Vec", "<") || matches(t, "Slice", "<") {
		return code("Vec::new()")
	}
	if len(t) == 1 {
		switch {
		case t[0].text == "[":
			if inner := zeroOf(t[0].kids[:len(t[0].kids)-2]); len(inner) == 1 {
				return code("[$; $]", inner, t[0].kids[len(t[0].kids)-1:])
			}
		case t[0].text == "(" && len(t[0].kids) == 0:
			return code("()")
		case t[0].text == "bool":
			return code("false")
		case t[0].text == "f32" || t[0].text == "f64":
			return code("0.0")
		case integer.MatchString(t[0].text):
			return code("0")
		case t[0].text == "String" || t[0].text == "GoString":
			return code("String::new()")
		case isWord(t[0]):
			return code("$::default()", t)
		}
	}
	return code("Default::default()")
}

var integer = regexp.MustCompile(`^[iu](?:8|16|32|64|size)$`)

func read(place *node) []*node {
	at := place.kids
	last := at[len(at)-1]
	if place.fromMap {
		take := "copied"
		if place.copied {
			take = "cloned"
		}
		return code("$.get($)."+take+"().unwrap_or_default()", at[:len(at)-1], key(last.kids))
	}
	for i, n := range at {
		if n.text == "[" && i > 0 && !n.kids[len(n.kids)-1].index {
			n.kids = position(n.kids)
		}
	}
	last.copied = last.copied || place.copied
	return at
}

func key(k []*node) []*node {
	literal := isLiteral(k)
	k = borrow(k)
	if literal {
		return k
	}
	return code("&$", atom(k))
}

func (s *swaps) after(out, list []*node) ([]*node, int) {
	if list[0].text == "[" && len(out) > 0 && out[len(out)-1].copied {
		out[len(out)-1].copied, list[0].copied = false, true
		return nil, 0
	}
	if matches(list, "=", "Zero", "::", "zero", "(") {
		for colon := len(out) - 1; colon > 0 && out[colon].text != ";"; colon-- {
			if out[colon].text == ":" {
				return append(slices.Clone(out), code(" = $", zeroOf(copies(out[colon+1:])))...), 5
			}
		}
	}
	if list[0].text != "." || len(list) < 2 || len(out) == 0 {
		return nil, 0
	}
	last := out[len(out)-1]
	if len(list) < 3 || list[2].text != "(" {
		if last.copied {
			last.copied, list[1].copied = false, true
		}
		return nil, 0
	}
	if list[1].text == "into_iter" {
		return nil, 0
	}
	if !slices.Contains(borrowing, list[1].text) {
		return nil, 0
	}
	last.copied, last.literal = false, false
	from := chainStart(out)
	before, x := out[:from], slices.Clone(out[from:])
	switch list[1].text {
	case "len":
		n := looseCode("$.len() as isize", x)
		n[0].space = x[0].space
		return append(slices.Clone(before), n...), 3
	case "get_ok":
		return append(slices.Clone(before), code("$.get($).map_or_else(Default::default, |v| (v.clone(), true))", x, key(list[2].kids[1:]))...), 3
	case "update":
		if list[2].fromMap {
			return append(slices.Clone(before), updated(x, list[2])...), 3
		}
	case "delete":
		if list[2].fromMap {
			x[0].changes = true
			return append(slices.Clone(before), code("$.remove($)", x, key(list[2].kids[1:]))...), 3
		}
	case "range":
		if list[2].fromMap {
			return append(slices.Clone(before), code("$.clone()", x)...), 3
		}
		return through(before, x, "$.iter().cloned()", "0..$.len() as isize", "(0isize..).zip($.iter().cloned())"), 3
	case "runes":
		return through(before, x, "$.chars().map(|c| c as i32)", "$.char_indices().map(|(i, _)| i as isize)", "$.char_indices().map(|(i, c)| (i as isize, c as i32))"), 3
	}
	return nil, 0
}

func through(before, x []*node, values, places, both string) []*node {
	if !matches(before[len(before)-2:], "(", "in") {
		return append(slices.Clone(before), code("gort")...)
	}
	names := split(before[len(before)-2].kids)
	head := slices.Clone(before[:len(before)-2])
	switch {
	case names[0][0].text == "_":
		return append(head, code(" $ in "+values, names[1], x)...)
	case names[1][0].text == "_":
		return append(head, code(" $ in "+places, names[0], x)...)
	}
	return append(slices.Clone(before), code(both, x)...)
}

func texts(list []*node) []*node {
	for i := 1; i+1 < len(list); i++ {
		switch op := list[i].text; {
		case slices.Contains([]string{"==", "!=", "<", "<=", ">", ">="}, op):
			from, end := sumStart(list, i), sumEnd(list, i+1)
			left, right := joined(list[from:i]), joined(list[i+1:end])
			textToText := left.literal == right.literal
			literal := left.literal
			left.copied, left.literal, right.copied, right.literal = false, false, false, false
			if op == "==" || op == "!=" || textToText {
				continue
			}
			if literal {
				list = slices.Replace(list, i+1, end, asText(list[i+1:end])...)
			} else {
				list = slices.Replace(list, from, i, asText(list[from:i])...)
			}
			i = from + slices.IndexFunc(list[from:], func(n *node) bool { return n.text == op })
		case op == "+" && list[i].joins:
			list[i].joins = false
			end := operandEnd(list, i+1)
			right := list[i+1 : end]
			left := list[chainStart(list[:i]):i]
			if place := left[len(left)-1]; !place.copied && !place.literal && staysNeeded(left, right) {
				place.copied = true
			}
			literal := isLiteral(right)
			borrow(right)
			if !literal {
				list = slices.Insert(list, i+1, code(" &")...)
				list[i+2].space = ""
			}
		}
	}
	return list
}

func sumStart(list []*node, end int) int {
	from := chainStart(list[:end])
	for from > 0 && slices.Contains([]string{"&", "+"}, list[from-1].text) {
		from--
		if list[from].text == "+" {
			from = chainStart(list[:from])
		}
	}
	return from
}

func sumEnd(list []*node, from int) int {
	end := operandEnd(list, from)
	for end < len(list) && list[end].text == "+" {
		end = operandEnd(list, end+1)
	}
	return end
}

func joined(side []*node) *node {
	if slices.ContainsFunc(side, func(n *node) bool { return n.text == "+" }) {
		return &node{}
	}
	return side[len(side)-1]
}

func asText(side []*node) []*node {
	return code("$.as_str()", atom(texts(slices.Clone(side))))
}

func staysNeeded(left, right []*node) bool {
	if !isOperand(left[0]) || slices.ContainsFunc(left, func(n *node) bool { return n.text == "(" || n.text == "::" }) {
		return false
	}
	return slices.ContainsFunc(left, func(n *node) bool { return n.text == "[" }) || names(right, left[0].text)
}

func names(list []*node, name string) bool {
	return slices.ContainsFunc(list, func(n *node) bool { return n.text == name || names(n.kids, name) })
}

func loosened(list []*node) []*node {
	var out []*node
	for i, n := range list {
		alone := (i == 0 || slices.Contains([]string{"=", ",", "return", "=>"}, list[i-1].text)) &&
			(i == len(list)-1 || slices.Contains([]string{";", ","}, list[i+1].text))
		if n.loose && alone {
			n.kids[0].space = n.space
			out = append(out, n.kids...)
			continue
		}
		out = append(out, n)
	}
	return out
}

func derived(list []*node) ([]*node, int) {
	traits := "Clone, Copy, Default, PartialEq"
	if list[1].copied {
		traits = "Clone, Default, PartialEq"
	}
	if !matches(list, "#", "[", "#", "[", "pub", "struct", "") {
		return nil, 0
	}
	if inside := list[7].kids; list[7].text == "(" && len(inside) == 2 && !isGroup(inside[1]) {
		traits += ", PartialOrd"
	}
	return code("#[derive(" + traits + ")]\n"), 4
}

func limit(name string) []*node {
	switch name {
	case "Pi":
		return code("std::f64::consts::PI")
	case "E":
		return code("std::f64::consts::E")
	}
	end, bits := name[:3], name[3:]
	kind := "i"
	if rest, unsigned := strings.CutPrefix(bits, "Uint"); unsigned {
		kind, bits = "u", rest
	} else {
		bits = strings.TrimPrefix(bits, "Int")
	}
	if bits == "" {
		return code("isize::" + strings.ToUpper(end))
	}
	return looseCode(kind + bits + "::" + strings.ToUpper(end) + " as isize")
}

var (
	written = strings.Fields(`self Self super std derive Clone Copy Default PartialEq PartialOrd String str Vec HashMap
		bool true false i8 i16 i32 i64 isize u8 u16 u32 u64 usize f32 f64 v c i main main_go`)
	writtenAfterDot = strings.Fields(`len push extend insert remove iter into_iter enumerate cloned copied clone zip chars char_indices map get unwrap_or_default map_or_else
		wrapping_div wrapping_rem wrapping_neg contains starts_with ends_with trim to_string as_str sqrt abs floor ceil trunc`)
	writtenAfterColons = strings.Fields(`collections consts f64 PI E MAX MIN String Vec HashMap array from_fn from new len default`)
	writtenMacros      = strings.Fields("vec println format unreachable")

	readNames   = strings.Fields("gort Zero args Variadic lit fmt math strings strconv go_index go_div go_rem go_shl go_shr")
	readMethods = strings.Fields("runes get_ok range")

	borrowing     = strings.Fields("len get_ok update delete range runes")
	replacedNames = strings.Fields("GoString Slice Map Empty nil into main_go")
)

var temporary = regexp.MustCompile(`^(?:a|arg|by|case|k|old|t|tag|v|value)[0-9]*$|^result[0-9]+_$`)

func leftover(list []*node, names map[string]bool) string {
	for i, n := range list {
		if isWord(n) {
			name := strings.TrimRight(strings.TrimPrefix(n.text, "r#"), "_")
			if n.text != "_" && !names[name] && !names[n.text] && !slices.Contains(whereItStands(list, i), n.text) && !slices.Contains(keywords, n.text) && !temporary.MatchString(n.text) {
				return n.text
			}
		}
		if inside := leftover(n.kids, names); inside != "" {
			return inside
		}
	}
	return ""
}

func whereItStands(list []*node, i int) []string {
	switch {
	case i > 0 && list[i-1].text == ".":
		return writtenAfterDot
	case i > 0 && list[i-1].text == "::":
		return writtenAfterColons
	case i+2 < len(list) && list[i+1].text == "!" && isGroup(list[i+2]):
		return writtenMacros
	}
	return written
}

type File struct {
	Module, Rust string
	Main         bool
}

func Swap(files []File, names map[string]bool) string {
	var modules strings.Builder
	for _, f := range files {
		if !f.Main {
			modules.WriteString("mod " + f.Module + ";\nuse " + f.Module + "::*;\n")
		}
	}
	for i, f := range files {
		list, end := parse(f.Rust)
		s := &swaps{}
		list = s.all(withoutUses(list, f.Main))
		markMutable(list, map[string]*node{})
		if left := leftover(list, names); left != "" {
			return "it still needs " + left + " from the library"
		}
		if f.Main {
			startsHere(list)
		}
		var b strings.Builder
		write(&b, list)
		b.WriteString(end)
		uses := ""
		if s.maps {
			uses = "use std::collections::HashMap;\n"
		}
		rust := b.String()
		if f.Main {
			uses = rules.LintHeader + uses + "\n" + modules.String()
		}
		files[i].Rust = strings.Replace(rust, fileStart, fileStart+uses+"\n", 1)
	}
	return ""
}

const fileStart = "// Translated from Go by go2rust.\n\n"

func withoutUses(list []*node, main bool) []*node {
	var out []*node
	space := ""
	for i := 0; i < len(list); i++ {
		if list[i].text == "use" && (main || !matches(list[i:], "use", "super")) {
			space += list[i].space
			for list[i].text != ";" {
				i++
			}
			continue
		}
		list[i].space = space + list[i].space
		space = ""
		out = append(out, list[i])
	}
	return out
}

func startsHere(list []*node) {
	for i, n := range list {
		if n.text == "main_go" {
			n.text = "main"
			if i > 1 && matches(list[i-2:], "pub", "fn") {
				list[i-2].text = ""
			}
		}
		startsHere(n.kids)
	}
}
