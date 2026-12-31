package plain

import (
	"math"
	"math/big"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"unicode"
)

type program struct {
	files     [][]*node
	variables []*variable
}

var lints = []struct {
	name  string
	fires func(*program) bool
}{
	{"arithmetic_overflow", (*program).constantArithmetic},
	{"clippy::absurd_extreme_comparisons", somewhere(comparesAtAnExtreme)},
	{"clippy::almost_swapped", somewhere(swapsByHand)},
	{"clippy::approx_constant", somewhere(isNearAConstant)},
	{"clippy::assign_op_pattern", somewhere(assignsWhatItReads)},
	{"clippy::bad_bit_mask", somewhere(comparesBits)},
	{"clippy::bool_comparison", somewhere(comparesWith("true", "false"))},
	{"clippy::collapsible_if", somewhere(ifHolding(onlyAnIf))},
	{"clippy::comparison_to_empty", somewhere(comparesWith(`""`))},
	{"clippy::eq_op", somewhere(comparesWithItself)},
	{"clippy::erasing_op", somewhere(calculatesWith("0", "*", "&", "/", "%"))},
	{"clippy::field_reassign_with_default", somewhere(startsWith("Default", "::", "default", "(", ";", "", ".", "", "="))},
	{"clippy::format_in_format_args", somewhere(printsAFormat)},
	{"clippy::identity_op", somewhere(func(list []*node, i int) bool {
		return calculatesWith("0", "+", "-", "|", "^")(list, i) || calculatesWith("1", "*", "/")(list, i)
	})},
	{"clippy::if_same_then_else", somewhere(repeatsABranch)},
	{"clippy::implicit_saturating_sub", somewhere(ifHolding(onlyASubtraction))},
	{"clippy::ineffective_bit_mask", somewhere(comparesBits)},
	{"clippy::len_zero", somewhere(comparesALength)},
	{"clippy::manual_checked_ops", somewhere(ifHolding(func(block *node) bool { return names(block.kids, "/") }))},
	{"clippy::manual_div_ceil", somewhere(func(list []*node, i int) bool {
		return list[i].text == "/" && i > 0 && list[i-1].text == "(" && strings.Contains(joined(list[i-1:i]), "+")
	})},
	{"clippy::manual_is_multiple_of", somewhere(func(list []*node, i int) bool {
		return isEquality(list[i].text) && joinsTwo(list, i) && strings.Contains(sidesOf(list, i), "%") && strings.Contains(sidesOf(list, i), "0u")
	})},
	{"clippy::manual_range_contains", somewhere(comparesTwice)},
	{"clippy::manual_swap", somewhere(swapsByHand)},
	{"clippy::modulo_one", somewhere(calculatesWith("1", "%"))},
	{"clippy::needless_bool", somewhere(ifHolding(onlyTrueOrFalse))},
	{"clippy::needless_else", somewhere(startsWithNothing("else"))},
	{"clippy::needless_ifs", somewhere(func(list []*node, i int) bool {
		if list[i].text != "if" {
			return false
		}
		blocks, always := branches(statements(list[i:])[0])
		return len(blocks) == 1 && !always && nothing(blocks[0])
	})},
	{"clippy::needless_return", (*program).keepsAReturn},
	{"clippy::neg_multiply", somewhere(func(list []*node, i int) bool {
		if strength(list, i) != product || list[i].text != "*" {
			return false
		}
		_, right := sides(list, i)
		return negativeOne(right)
	})},
	{"clippy::never_loop", somewhere(func(list []*node, i int) bool {
		return isLoop(list, i) && slices.ContainsFunc(statements(list[blockIn(list, i)].kids), diverges)
	})},
	{"clippy::same_item_push", somewhere(func(list []*node, i int) bool {
		if !rangeLoop(list, i) {
			return false
		}
		body := list[blockIn(list, i)].kids
		if len(body) != 5 || !matches(body, "", ".", "push", "(", ";") || len(body[3].kids) != 1 {
			return false
		}
		return unicode.IsDigit(firstLetter(body[3].kids[0].text))
	})},
	{"clippy::should_implement_trait", somewhere(takesAName(traitMethods.MatchString))},
	{"clippy::too_many_arguments", somewhere(func(list []*node, i int) bool { return list[i].text == "fn" && len(split(list[i+2].kids)) > 7 })},
	{"clippy::unnecessary_to_owned", somewhere(func(list []*node, i int) bool {
		return rangeLoop(list, i) && has(list[i:blockIn(list, i)], "cloned")
	})},
	{"clippy::upper_case_acronyms", somewhere(func(list []*node, i int) bool {
		return matches(list[i:], "struct", "") && (i == 0 || list[i-1].text != "pub") && len(unmarked(list[i+1].text)) > 2 && strings.IndexFunc(unmarked(list[i+1].text), func(r rune) bool { return !unicode.IsUpper(r) }) < 0
	})},
	{"clippy::useless_format", somewhere(func(list []*node, i int) bool {
		return matches(list[i:], "format", "!", "(") && (len(list[i+2].kids) == 1 || list[i+2].kids[0].text == `"{}"`)
	})},
	{"clippy::useless_vec", somewhere(func(list []*node, i int) bool {
		if !matches(list[i:], "vec", "!", "[") {
			return false
		}
		args := list[i+2].kids
		return len(args) > 0 && (!has(args, ";") || unicode.IsDigit(firstLetter(args[len(args)-1].text)))
	})},
	{"clippy::vec_init_then_push", somewhere(startsWith("Vec", "::", "new", "(", ";", "", ".", "push"))},
	{"clippy::wrong_self_convention", somewhere(takesAName(conversions.MatchString))},
	{"dead_code", (*program).keepsWhatNothingUses},
	{"non_camel_case_types", somewhere(func(list []*node, i int) bool {
		return i > 0 && (list[i-1].text == "struct" || list[i-1].text == "type") && (unicode.IsLower(firstLetter(list[i].text)) || strings.Contains(strings.Trim(list[i].text, "_"), "_"))
	})},
	{"non_snake_case", (*program).namesInCapitals},
	{"non_upper_case_globals", somewhere(func(list []*node, i int) bool {
		return i > 0 && list[i-1].text == "const" && strings.ContainsFunc(list[i].text, unicode.IsLower)
	})},
	{"unconditional_panic", (*program).constantPanic},
	{"unreachable_code", somewhere(func(list []*node, i int) bool {
		if list[i].text != "{" {
			return false
		}
		all := statements(list[i].kids)
		return len(all) > 1 && slices.ContainsFunc(all[:len(all)-1], diverges)
	})},
	{"unused_assignments", (*program).mayWasteAValue},
	{"unused_comparisons", somewhere(comparesWithALimit)},
	{"unused_imports", somewhere(startsWith("use", "", "::", "*"))},
	{"unused_variables", (*program).keepsAnUnreadVariable},
}

func (p *program) named() []string {
	var fire []string
	for _, lint := range lints {
		if lint.fires(p) {
			fire = append(fire, lint.name)
		}
	}
	return fire
}

func somewhere(at func(list []*node, i int) bool) func(*program) bool {
	var within func(list []*node) bool
	within = func(list []*node) bool {
		for i, n := range list {
			if at(list, i) || within(n.kids) {
				return true
			}
		}
		return false
	}
	return func(p *program) bool { return slices.ContainsFunc(p.files, within) }
}

func joined(list []*node) string {
	var b strings.Builder
	for _, n := range list {
		b.WriteString(n.text + joined(n.kids))
		if isGroup(n) {
			b.WriteString(n.end[len(n.end)-1:])
		}
	}
	return b.String()
}

func startsWith(texts ...string) func([]*node, int) bool {
	return func(list []*node, i int) bool { return matches(list[i:], texts...) }
}

func startsWithNothing(before string) func([]*node, int) bool {
	return func(list []*node, i int) bool { return matches(list[i:], before, "{") && len(list[i+1].kids) == 0 }
}

func has(list []*node, text string) bool {
	return slices.ContainsFunc(list, func(n *node) bool { return n.text == text })
}

func rangeLoop(list []*node, i int) bool {
	return list[i].text == "for" && slices.ContainsFunc(list[i:blockIn(list, i)], func(n *node) bool { return n.text == "in" })
}
func isLoop(list []*node, i int) bool {
	return rangeLoop(list, i) || list[i].text == "while" || list[i].text == "loop"
}

func isEquality(text string) bool { return text == "==" || text == "!=" }

func isComparison(text string) bool {
	return slices.Contains([]string{"==", "!=", "<", "<=", ">", ">="}, text)
}

func joinsTwo(list []*node, i int) bool {
	return i > 0 && i+1 < len(list) && (isOperand(list[i-1]) || isGroup(list[i-1]))
}

func comparesWith(values ...string) func([]*node, int) bool {
	return func(list []*node, i int) bool {
		if !isEquality(list[i].text) || !joinsTwo(list, i) {
			return false
		}
		left, right := sides(list, i)
		return slices.Contains(values, joined(left)) || slices.Contains(values, joined(right))
	}
}

func sidesOf(list []*node, i int) string {
	left, right := sides(list, i)
	return joined(left) + " " + joined(right)
}

func comparesBits(list []*node, i int) bool {
	if !isComparison(list[i].text) || !joinsTwo(list, i) {
		return false
	}
	for _, operand := range []*node{list[i-1], list[i+1]} {
		for j, n := range operand.kids {
			if (n.text == "|" || n.text == "&") && joinsTwo(operand.kids, j) {
				return true
			}
		}
	}
	return false
}

func comparesALength(list []*node, i int) bool {
	if !isComparison(list[i].text) || !joinsTwo(list, i) {
		return false
	}
	text := sidesOf(list, i)
	return strings.Contains(text, ".len()") && (strings.Contains(text, "0isize") || strings.Contains(text, "1isize"))
}

var number = regexp.MustCompile(`^([0-9]+)([iu])(8|16|32|64|size)$`)

func negativeOne(value []*node) bool {
	if matches(value, "(") {
		value = value[0].kids
	}
	if !matches(value, "-", "") {
		return false
	}
	n := value[1].text
	parts := number.FindStringSubmatch(n)
	return n == "1" || parts != nil && parts[1] == "1"
}

func calculatesWith(value string, operators ...string) func([]*node, int) bool {
	is := func(side []*node) bool {
		if len(side) != 1 {
			return false
		}
		m := number.FindStringSubmatch(side[0].text)
		return side[0].text == value || m != nil && m[1] == value
	}
	return func(list []*node, i int) bool {
		if !slices.Contains(operators, list[i].text) || strength(list, i) == ungroupable {
			return false
		}
		left, right := sides(list, i)
		return is(left) || is(right)
	}
}

func comparesAtAnExtreme(list []*node, i int) bool {
	if comparesWithALimit(list, i) {
		return true
	}
	if !isComparison(list[i].text) || !joinsTwo(list, i) {
		return false
	}
	left, right := sides(list, i)
	switch list[i].text {
	case "<=":
		return isLimit(left, true) || isLimit(right, false)
	case ">=":
		return isLimit(right, true) || isLimit(left, false)
	}
	return false
}

func comparesWithALimit(list []*node, i int) bool {
	op := list[i].text
	if !isComparison(op) || isEquality(op) || !joinsTwo(list, i) || isGroup(list[i]) {
		return false
	}
	left, right := sides(list, i)
	if op == ">" || op == ">=" {
		left, right = right, left
	}
	return isLimit(left, op == "<" || op == ">") || isLimit(right, op == "<=" || op == ">=")
}

func isLimit(side []*node, high bool) bool {
	if len(side) == 1 && side[0].text == "(" {
		side = side[0].kids
	}
	negative := len(side) == 2 && side[0].text == "-"
	if !negative && len(side) != 1 && !(len(side) == 3 && side[1].text == "::") {
		return false
	}
	last := side[len(side)-1]
	if last.text == "MIN" || last.text == "MAX" {
		return high == (last.text == "MAX")
	}
	m := number.FindStringSubmatch(last.text)
	if m == nil {
		return false
	}
	if m[1] == "0" {
		return !high && m[2] == "u"
	}
	if high == negative {
		return false
	}
	bits, err := strconv.Atoi(m[3])
	if err != nil {
		bits = 64
	}
	if m[2] == "i" {
		bits--
	}
	bound := new(big.Int).Lsh(big.NewInt(1), uint(bits))
	if high {
		bound.Sub(bound, big.NewInt(1))
	}
	return m[1] == bound.String()
}

var knownConstants = []float64{
	math.E, math.Pi, math.Phi, math.Sqrt2, math.Ln2, math.Ln10, math.Log2E, math.Log10E, 2 * math.Pi, 0.5772156649015329,
	1 / math.Pi, 2 / math.Pi, 1 / math.Sqrt2, 2 / math.SqrtPi, math.Pi / 2, math.Pi / 3, math.Pi / 4, math.Pi / 6, math.Pi / 8, math.Ln2 / math.Ln10, math.Ln10 / math.Ln2,
}

func isNearAConstant(list []*node, i int) bool {
	digits := strings.TrimSuffix(strings.TrimSuffix(list[i].text, "f64"), "f32")
	_, after, _ := strings.Cut(digits, ".")
	value, err := strconv.ParseFloat(digits, 64)
	if err != nil || len(after) < 2 {
		return false
	}
	return slices.ContainsFunc(knownConstants, func(known float64) bool { return math.Abs(value-known) < math.Pow10(-len(after)) })
}

func comparesTwice(list []*node, i int) bool {
	if list[i].text != "&&" && list[i].text != "||" || !joinsTwo(list, i) {
		return false
	}
	left, right := sides(list, i)
	other := compared(right)
	return slices.ContainsFunc(compared(left), func(side string) bool { return slices.Contains(other, side) })
}

func compared(list []*node) []string {
	var found []string
	for i, n := range list {
		if isComparison(n.text) && !isEquality(n.text) && joinsTwo(list, i) {
			left, right := sides(list, i)
			found = append(found, joined(left), joined(right))
		}
		found = append(found, compared(n.kids)...)
	}
	return found
}

func ifHolding(holds func(block *node) bool) func([]*node, int) bool {
	return func(list []*node, i int) bool {
		if list[i].text != "if" {
			return false
		}
		blocks, _ := branches(statements(list[i:])[0])
		return slices.ContainsFunc(blocks, holds)
	}
}

type arm struct {
	pattern []*node
	body    *node
}

func arms(list []*node, i int) []arm {
	if list[i].text != "match" {
		return nil
	}
	var all []arm
	start := 0
	kids := list[blockIn(list, i)].kids
	for j, n := range kids {
		if n.text == "=>" {
			all = append(all, arm{kids[start:j], kids[j+1]})
			start = j + 2
		}
	}
	return all
}

func (p *program) matchesOnNames() bool {
	return somewhere(func(list []*node, i int) bool {
		return slices.ContainsFunc(arms(list, i), func(a arm) bool {
			return slices.ContainsFunc(a.pattern, func(n *node) bool { return isConstantName(n.text) })
		})
	})(p)
}

func isConstantName(text string) bool {
	return word.MatchString(text) && strings.ContainsFunc(text, unicode.IsUpper) && !strings.ContainsFunc(text, unicode.IsLower)
}

func nothing(block *node) bool { return len(block.kids) == 0 }

func onlyAnIf(block *node) bool {
	return matches(block.kids, "if") && len(statements(block.kids)) == 1
}

func onlyASubtraction(block *node) bool {
	return len(statements(block.kids)) == 1 && (has(block.kids, "-=") || has(block.kids, "-"))
}

func onlyTrueOrFalse(block *node) bool {
	return slices.Contains([]string{"true", "false", "returntrue;", "returnfalse;"}, joined(block.kids))
}

func repeatsABranch(list []*node, i int) bool {
	if list[i].text != "if" {
		return false
	}
	blocks, _ := branches(statements(list[i:])[0])
	for j := 1; j < len(blocks); j++ {
		if joined(blocks[j-1:j]) == joined(blocks[j:j+1]) {
			return true
		}
	}
	return false
}

func swapsByHand(list []*node, i int) bool {
	if list[i].text != "{" {
		return false
	}
	all := statements(list[i].kids)
	for j := 1; j < len(all); j++ {
		place, value, stores := strings.Cut(strings.TrimSuffix(joined(all[j-1]), ";"), "=")
		next, given, storesNext := strings.Cut(strings.TrimSuffix(joined(all[j]), ";"), "=")
		if stores && storesNext && value == next && (strings.HasPrefix(place, "let") || place == given) {
			return true
		}
	}
	return false
}

var (
	traitMethods = regexp.MustCompile(`^(add|as_mut|as_ref|bitand|bitor|bitxor|borrow|borrow_mut|clone|cmp|default|deref|deref_mut|div|drop|eq|from_iter|from_str|hash|index|index_mut|into_iter|mul|neg|next|not|rem|shl|shr|sub)$`)
	conversions  = regexp.MustCompile(`^(as|from|into|is|to)_`)
)

func takesAName(taken func(string) bool) func([]*node, int) bool {
	return func(list []*node, i int) bool {
		return list[i].text == "impl" && slices.ContainsFunc(statements(list[blockIn(list, i)].kids), func(method []*node) bool {
			at := slices.IndexFunc(method, func(n *node) bool { return n.text == "fn" })
			return taken(unmarked(method[at+1].text))
		})
	}
}

func printsAFormat(list []*node, i int) bool {
	return (matches(list[i:], "println", "!", "(") || matches(list[i:], "format", "!", "(")) && slices.ContainsFunc(split(list[i+2].kids), func(value []*node) bool { return matches(value, "format", "!") })
}

func (p *program) constantArithmetic() bool {
	if !p.calculates() {
		return false
	}
	return somewhere(func(list []*node, i int) bool {
		switch list[i].text {
		case "+", "*", "-", "+=", "*=", "-=":
			if i+1 >= len(list) {
				return false
			}
			if !joinsTwo(list, i) {
				return list[i].text == "-" && list[i+1].literal
			}
			left, right := sides(list, i)
			return isKnown(left) && isKnown(right)
		}
		return false
	})(p)
}

func isKnown(side []*node) bool {
	return len(side) == 1 && (side[0].literal || unicode.IsDigit(firstLetter(side[0].text)))
}

func (p *program) constantPanic() bool {
	return somewhere(func(list []*node, i int) bool {
		if list[i].text == "[" {
			return (i < 2 || !matches(list[i-2:], "vec", "!")) && has(list[i].kids, ";")
		}
		return mayPanic(list, i)
	})(p) && somewhere(mayPanic)(p)
}

func (p *program) calculates() bool {
	return somewhere(func(list []*node, i int) bool {
		switch text := list[i].text; text {
		case "+", "+=":
			return !matches(list[i+1:], "&") && !strings.HasPrefix(list[i+1].text, `"`)
		case "-=", "*=":
			return true
		case "*":
			return joinsTwo(list, i)
		case "-":
			return joinsTwo(list, i) || !unicode.IsDigit(firstLetter(list[i+1].text))
		}
		return false
	})(p)
}

func assignsWhatItReads(list []*node, i int) bool {
	if list[i].text != "=" {
		return false
	}
	value := statements(list[i+1:])[0]
	if len(value) > 0 && value[len(value)-1].text == ";" {
		value = value[:len(value)-1]
	}
	place := joined(list[chainStart(list[:i]):i])
	loosest := weakest(value)
	if loosest <= comparison || loosest >= cast {
		return false
	}
	for j := len(value) - 1; j > 0; j-- {
		if strength(value, j) == loosest {
			return joined(value[:j]) == place || joined(value[j+1:]) == place
		}
	}
	return false
}

func comparesWithItself(list []*node, i int) bool {
	if isGroup(list[i]) || !slices.Contains([]string{"==", "!=", "<", "<=", ">", ">=", "&&", "||", "-", "/", "%", "&", "|", "^"}, list[i].text) || !joinsTwo(list, i) {
		return false
	}
	left, right := sides(list, i)
	return withoutSuffix(left) == withoutSuffix(right)
}

func withoutSuffix(side []*node) string {
	text := joined(side)
	if parts := number.FindStringSubmatch(text); parts != nil {
		return parts[1]
	}
	return text
}

func mayPanic(list []*node, i int) bool {
	switch list[i].text {
	case "/", "%", "/=", "%=":
		return !unicode.IsDigit(firstLetter(list[i+1].text))
	case "[":
		return i > 0 && (isOperand(list[i-1]) || isGroup(list[i-1])) && !(len(list[i].kids) == 1 && unicode.IsDigit(firstLetter(list[i].kids[0].text)))
	}
	return false
}

func (p *program) keepsAReturn() bool {
	return somewhere(func(list []*node, i int) bool {
		body := blockIn(list, i)
		return list[i].text == "fn" && body < len(list) && endsInReturn(list[body])
	})(p)
}

func endsInReturn(block *node) bool {
	all := statements(block.kids)
	if len(all) == 0 {
		return false
	}
	last := all[len(all)-1]
	blocks, _ := branches(last)
	return last[0].text == "return" || slices.Contains([]string{"{", "if", "match"}, last[0].text) && slices.ContainsFunc(blocks, endsInReturn)
}

func firstLetter(name string) rune {
	for _, r := range strings.TrimLeft(strings.TrimPrefix(name, "r#"), "_") {
		return r
	}
	return 0
}

func (p *program) namesInCapitals() bool {
	badly := func(name string) bool {
		name = strings.Trim(strings.TrimPrefix(name, "r#"), "_'")
		return strings.ContainsFunc(name, unicode.IsUpper) || strings.Contains(name, "__")
	}
	if slices.ContainsFunc(p.variables, func(v *variable) bool { return badly(v.name) }) {
		return true
	}
	return somewhere(func(list []*node, i int) bool {
		follows := i > 0 && (list[i-1].text == "fn" || list[i-1].text == "mod")
		return badly(list[i].text) && (follows || (i == 0 || list[i-1].text != "const" && list[i-1].text != "static") && matches(list[i+1:], ":"))
	})(p)
}

func (p *program) mayWasteAValue() bool {
	return slices.ContainsFunc(p.variables, func(v *variable) bool { return v.mayWaste || v.partly && !v.read })
}

func (p *program) keepsAnUnreadVariable() bool {
	return slices.ContainsFunc(p.variables, func(v *variable) bool { return v.name != "self" && !v.read })
}

func itemsOf(list []*node) map[string][]*node {
	items := map[string][]*node{}
	for _, item := range statements(list) {
		for i, n := range item {
			if n.text == "impl" {
				for name, method := range itemsOf(item[blockIn(item, i)].kids) {
					items[name] = append(items[name], method...)
				}
				break
			}
			if slices.Contains([]string{"fn", "const", "struct", "type"}, n.text) {
				items[item[i+1].text] = append(items[item[i+1].text], item[i+2:]...)
				break
			}
		}
	}
	return items
}

func (p *program) keepsWhatNothingUses() bool {
	items := map[string][]*node{}
	for _, file := range p.files {
		for name, item := range itemsOf(file) {
			items[name] = append(items[name], item...)
		}
	}
	reached := map[string]bool{}
	fields := map[string]bool{}
	var reach func(list []*node)
	visit := func(name string) {
		if item, found := items[name]; found && !reached[name] {
			reached[name] = true
			reach(item)
		}
	}
	reach = func(list []*node) {
		for i, n := range list {
			if !matches(list[i+1:], "!") {
				visit(n.text)
			}
			if i > 0 && list[i-1].text == "." {
				fields[n.text] = true
			}
			reach(n.kids)
		}
	}
	visit("main")
	return len(reached) < len(items) || slices.ContainsFunc(p.files, func(file []*node) bool { return hasAnUnreadField(file, fields) })
}

func hasAnUnreadField(file []*node, read map[string]bool) bool {
	for i, n := range file {
		if n.text != "struct" {
			if hasAnUnreadField(n.kids, read) {
				return true
			}
			continue
		}
		inside := file[i+2]
		if inside.text == "(" && !read["0"] {
			return true
		}
		for _, field := range split(inside.kids) {
			if inside.text == "{" && len(field) > 1 && !read[field[slices.IndexFunc(field, func(n *node) bool { return n.text == ":" })-1].text] {
				return true
			}
		}
	}
	return false
}
