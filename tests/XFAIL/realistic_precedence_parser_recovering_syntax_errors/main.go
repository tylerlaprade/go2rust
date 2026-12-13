package main

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"unicode"
)

type TokKind int

const (
	NUM TokKind = iota
	IDENT
	OP
	LPAREN
	RPAREN
	COMMA
	EOF
)

var kindNames = [...]string{"NUM", "IDENT", "OP", "(", ")", ",", "EOF"}

func (k TokKind) String() string { return kindNames[k] }

type Token struct {
	Kind TokKind
	Text string
	Pos  int
}

func (t Token) String() string { return fmt.Sprintf("%v(%q)@%d", t.Kind, t.Text, t.Pos) }

type SyntaxError struct {
	Pos int
	Msg string
}

func (e SyntaxError) Error() string { return fmt.Sprintf("syntax error at %d: %s", e.Pos, e.Msg) }

func lex(src string) ([]Token, error) {
	var toks []Token
	rs := []rune(src)
	for i := 0; i < len(rs); {
		r := rs[i]
		switch {
		case unicode.IsSpace(r):
			i++
		case unicode.IsDigit(r) || r == '.':
			j := i
			for j < len(rs) && (unicode.IsDigit(rs[j]) || rs[j] == '.' || rs[j] == 'e' || (j > i && (rs[j] == '-' || rs[j] == '+') && rs[j-1] == 'e')) {
				j++
			}
			toks = append(toks, Token{NUM, string(rs[i:j]), i})
			i = j
		case unicode.IsLetter(r) || r == '_':
			j := i
			for j < len(rs) && (unicode.IsLetter(rs[j]) || unicode.IsDigit(rs[j]) || rs[j] == '_') {
				j++
			}
			toks = append(toks, Token{IDENT, string(rs[i:j]), i})
			i = j
		case strings.ContainsRune("+-*/^%", r):
			toks = append(toks, Token{OP, string(r), i})
			i++
		case r == '(':
			toks = append(toks, Token{LPAREN, "(", i})
			i++
		case r == ')':
			toks = append(toks, Token{RPAREN, ")", i})
			i++
		case r == ',':
			toks = append(toks, Token{COMMA, ",", i})
			i++
		default:
			return nil, SyntaxError{i, fmt.Sprintf("unexpected %q", r)}
		}
	}
	return append(toks, Token{EOF, "", len(rs)}), nil
}

type Node interface {
	Eval(env map[string]float64) float64
	String() string
}

type (
	Num   float64
	Var   string
	Unary struct {
		Op byte
		X  Node
	}
	Binary struct {
		Op   byte
		L, R Node
	}
	Call struct {
		Fn   string
		Args []Node
	}
)

func (n Num) Eval(map[string]float64) float64 { return float64(n) }
func (n Num) String() string                  { return strconv.FormatFloat(float64(n), 'g', -1, 64) }
func (v Var) Eval(env map[string]float64) float64 {
	x, ok := env[string(v)]
	if !ok {
		panic(fmt.Errorf("undefined variable %s", string(v)))
	}
	return x
}
func (v Var) String() string { return string(v) }
func (u Unary) Eval(env map[string]float64) float64 {
	return -u.X.Eval(env)
}
func (u Unary) String() string { return fmt.Sprintf("(%c%v)", u.Op, u.X) }
func (b Binary) Eval(env map[string]float64) float64 {
	l, r := b.L.Eval(env), b.R.Eval(env)
	switch b.Op {
	case '+':
		return l + r
	case '-':
		return l - r
	case '*':
		return l * r
	case '/':
		return l / r
	case '%':
		return math.Mod(l, r)
	case '^':
		return math.Pow(l, r)
	}
	panic("bad op " + string(b.Op))
}
func (b Binary) String() string { return fmt.Sprintf("(%v %c %v)", b.L, b.Op, b.R) }

var funcs = map[string]func(...float64) float64{
	"sqrt": func(a ...float64) float64 { return math.Sqrt(a[0]) },
	"max": func(a ...float64) float64 {
		m := math.Inf(-1)
		for _, x := range a {
			m = math.Max(m, x)
		}
		return m
	},
	"hypot": func(a ...float64) float64 { return math.Hypot(a[0], a[1]) },
}

func (c Call) Eval(env map[string]float64) float64 {
	f, ok := funcs[c.Fn]
	if !ok {
		panic(fmt.Errorf("unknown function %s", c.Fn))
	}
	args := make([]float64, len(c.Args))
	for i, a := range c.Args {
		args[i] = a.Eval(env)
	}
	return f(args...)
}
func (c Call) String() string {
	parts := make([]string, len(c.Args))
	for i, a := range c.Args {
		parts[i] = a.String()
	}
	return c.Fn + "(" + strings.Join(parts, ", ") + ")"
}

type parser struct {
	toks []Token
	pos  int
}

func (p *parser) peek() Token { return p.toks[p.pos] }
func (p *parser) next() Token { t := p.toks[p.pos]; p.pos++; return t }
func (p *parser) expect(k TokKind) Token {
	t := p.next()
	if t.Kind != k {
		panic(SyntaxError{t.Pos, fmt.Sprintf("expected %v, got %v", k, t)})
	}
	return t
}

var prec = map[string]int{"+": 1, "-": 1, "*": 2, "/": 2, "%": 2, "^": 3}

func (p *parser) expr(minPrec int) Node {
	lhs := p.unary()
	for {
		t := p.peek()
		pr, ok := prec[t.Text]
		if t.Kind != OP || !ok || pr < minPrec {
			return lhs
		}
		p.next()
		next := pr + 1
		if t.Text == "^" {
			next = pr
		}
		lhs = Binary{t.Text[0], lhs, p.expr(next)}
	}
}

func (p *parser) unary() Node {
	if t := p.peek(); t.Kind == OP && t.Text == "-" {
		p.next()
		return Unary{'-', p.unary()}
	}
	return p.primary()
}

func (p *parser) primary() Node {
	t := p.next()
	switch t.Kind {
	case NUM:
		f, err := strconv.ParseFloat(t.Text, 64)
		if err != nil {
			panic(SyntaxError{t.Pos, err.Error()})
		}
		return Num(f)
	case IDENT:
		if p.peek().Kind == LPAREN {
			p.next()
			var args []Node
			for p.peek().Kind != RPAREN {
				args = append(args, p.expr(1))
				if p.peek().Kind == COMMA {
					p.next()
				}
			}
			p.expect(RPAREN)
			return Call{t.Text, args}
		}
		return Var(t.Text)
	case LPAREN:
		e := p.expr(1)
		p.expect(RPAREN)
		return e
	}
	panic(SyntaxError{t.Pos, "unexpected " + t.String()})
}

func Parse(src string) (n Node, err error) {
	toks, err := lex(src)
	if err != nil {
		return nil, err
	}
	defer func() {
		if r := recover(); r != nil {
			if se, ok := r.(SyntaxError); ok {
				err = se
				return
			}
			panic(r)
		}
	}()
	p := &parser{toks: toks}
	n = p.expr(1)
	p.expect(EOF)
	return n, nil
}

func Eval(n Node, env map[string]float64) (v float64, err error) {
	defer func() {
		if r := recover(); r != nil {
			switch x := r.(type) {
			case error:
				err = x
			default:
				err = fmt.Errorf("panic: %v", x)
			}
		}
	}()
	return n.Eval(env), nil
}

func main() {
	env := map[string]float64{"pi": math.Pi, "x": 3, "big": 1e300}
	inputs := []string{
		"1 + 2 * 3",
		"(1 + 2) * 3",
		"2 ^ 3 ^ 2",
		"-x ^ 2",
		"sqrt(16) + max(1, 7, 3) % 4",
		"hypot(3, 4) / 0",
		"-1 / 0 * 0",
		"big * big",
		"1.5e3 + 2.5e-1",
		"y + 1",
		"foo(1)",
		"1 + * 2",
		"3 $ 4",
		"(1 + 2",
		"1..2",
		"pi * x ^ 2",
	}
	for _, in := range inputs {
		n, err := Parse(in)
		if err != nil {
			var se SyntaxError
			fmt.Printf("%-28q parse error: %v (as SyntaxError: %t)\n", in, err, errors.As(err, &se))
			continue
		}
		v, err := Eval(n, env)
		if err != nil {
			fmt.Printf("%-28q %v => error: %v\n", in, n, err)
			continue
		}
		fmt.Printf("%-28q %v => %v | %.4f | %e | %s\n", in, n, v, v, v, strconv.FormatFloat(v, 'f', -1, 64))
	}
	toks, _ := lex("max(a_1, 2.5)")
	fmt.Println(toks)
	fmt.Printf("%v %d %x %08.3f %+d %U %c\n", Num(2.5), 42, 255, math.E, 7, 'λ', 0x1F600)
}
