// A program of the everyday kind: a calculator that reads lines from
// stdin, lexes them into tokens, parses them by precedence into an
// interface tree, and evaluates them with errors wrapped and unwrapped.
package main

import (
	"bufio"
	"errors"
	"fmt"
	"os"
	"strconv"
	"strings"
	"unicode"
)

type TokenKind int

const (
	NUM TokenKind = iota
	IDENT
	OP
	LPAREN
	RPAREN
	EOF
)

type Token struct {
	Kind TokenKind
	Text string
	Pos  int
}

func (t Token) String() string { return fmt.Sprintf("%d:%q", t.Kind, t.Text) }

type Lexer struct {
	src []rune
	pos int
}

func (l *Lexer) Next() (Token, error) {
	for l.pos < len(l.src) && unicode.IsSpace(l.src[l.pos]) {
		l.pos++
	}
	if l.pos >= len(l.src) {
		return Token{Kind: EOF, Pos: l.pos}, nil
	}
	start := l.pos
	c := l.src[l.pos]
	switch {
	case unicode.IsDigit(c):
		for l.pos < len(l.src) && (unicode.IsDigit(l.src[l.pos]) || l.src[l.pos] == '.') {
			l.pos++
		}
		return Token{NUM, string(l.src[start:l.pos]), start}, nil
	case unicode.IsLetter(c):
		for l.pos < len(l.src) && unicode.IsLetter(l.src[l.pos]) {
			l.pos++
		}
		return Token{IDENT, string(l.src[start:l.pos]), start}, nil
	case strings.ContainsRune("+-*/^=", c):
		l.pos++
		return Token{OP, string(c), start}, nil
	case c == '(':
		l.pos++
		return Token{LPAREN, "(", start}, nil
	case c == ')':
		l.pos++
		return Token{RPAREN, ")", start}, nil
	}
	return Token{}, fmt.Errorf("unexpected %q at %d", c, start)
}

type Node interface {
	Eval(env map[string]float64) (float64, error)
}

type Num float64
type Var string
type BinOp struct {
	Op   byte
	L, R Node
}
type Assign struct {
	Name string
	Val  Node
}

var ErrDivZero = errors.New("division by zero")

type UndefinedError struct{ Name string }

func (e UndefinedError) Error() string { return "undefined: " + e.Name }

func (n Num) Eval(map[string]float64) (float64, error) { return float64(n), nil }
func (v Var) Eval(env map[string]float64) (float64, error) {
	if x, ok := env[string(v)]; ok {
		return x, nil
	}
	return 0, UndefinedError{string(v)}
}
func (b *BinOp) Eval(env map[string]float64) (float64, error) {
	l, err := b.L.Eval(env)
	if err != nil {
		return 0, err
	}
	r, err := b.R.Eval(env)
	if err != nil {
		return 0, err
	}
	switch b.Op {
	case '+':
		return l + r, nil
	case '-':
		return l - r, nil
	case '*':
		return l * r, nil
	case '/':
		if r == 0 {
			return 0, fmt.Errorf("eval %v/%v: %w", l, r, ErrDivZero)
		}
		return l / r, nil
	case '^':
		res := 1.0
		for i := 0; i < int(r); i++ {
			res *= l
		}
		return res, nil
	}
	return 0, fmt.Errorf("bad op %c", b.Op)
}
func (a Assign) Eval(env map[string]float64) (float64, error) {
	v, err := a.Val.Eval(env)
	if err == nil {
		env[a.Name] = v
	}
	return v, err
}

type Parser struct {
	toks []Token
	i    int
}

func (p *Parser) peek() Token { return p.toks[p.i] }
func (p *Parser) next() Token  { t := p.toks[p.i]; p.i++; return t }

var prec = map[string]int{"+": 1, "-": 1, "*": 2, "/": 2, "^": 3}

func (p *Parser) parseExpr(minPrec int) (Node, error) {
	lhs, err := p.parsePrimary()
	if err != nil {
		return nil, err
	}
	for {
		t := p.peek()
		pr, ok := prec[t.Text]
		if t.Kind != OP || !ok || pr < minPrec {
			return lhs, nil
		}
		p.next()
		next := pr + 1
		if t.Text == "^" {
			next = pr
		}
		rhs, err := p.parseExpr(next)
		if err != nil {
			return nil, err
		}
		lhs = &BinOp{Op: t.Text[0], L: lhs, R: rhs}
	}
}

func (p *Parser) parsePrimary() (Node, error) {
	t := p.next()
	switch t.Kind {
	case NUM:
		f, err := strconv.ParseFloat(t.Text, 64)
		if err != nil {
			return nil, err
		}
		return Num(f), nil
	case IDENT:
		if p.peek().Kind == OP && p.peek().Text == "=" {
			p.next()
			v, err := p.parseExpr(1)
			if err != nil {
				return nil, err
			}
			return Assign{t.Text, v}, nil
		}
		return Var(t.Text), nil
	case LPAREN:
		n, err := p.parseExpr(1)
		if err != nil {
			return nil, err
		}
		if p.next().Kind != RPAREN {
			return nil, errors.New("expected )")
		}
		return n, nil
	case OP:
		if t.Text == "-" {
			n, err := p.parsePrimary()
			if err != nil {
				return nil, err
			}
			return &BinOp{'-', Num(0), n}, nil
		}
	}
	return nil, fmt.Errorf("unexpected token %v", t)
}

func parse(line string) (Node, error) {
	lx := &Lexer{src: []rune(line)}
	var toks []Token
	for {
		t, err := lx.Next()
		if err != nil {
			return nil, err
		}
		toks = append(toks, t)
		if t.Kind == EOF {
			break
		}
	}
	p := &Parser{toks: toks}
	n, err := p.parseExpr(1)
	if err != nil {
		return nil, err
	}
	if p.peek().Kind != EOF {
		return nil, fmt.Errorf("trailing %v", p.peek())
	}
	return n, nil
}

func main() {
	env := map[string]float64{"pi": 3.14159}
	sc := bufio.NewScanner(os.Stdin)
	line := 0
	for sc.Scan() {
		line++
		text := strings.TrimSpace(sc.Text())
		if text == "" || strings.HasPrefix(text, "#") {
			continue
		}
		n, err := parse(text)
		if err != nil {
			fmt.Printf("%d: parse error: %v\n", line, err)
			continue
		}
		v, err := n.Eval(env)
		var ue UndefinedError
		switch {
		case errors.Is(err, ErrDivZero):
			fmt.Printf("%d: %v (div)\n", line, err)
		case errors.As(err, &ue):
			fmt.Printf("%d: no variable %s\n", line, ue.Name)
		case err != nil:
			fmt.Printf("%d: error %v\n", line, err)
		default:
			fmt.Printf("%d: %s = %g [%T]\n", line, text, v, n)
		}
	}
	keys := []string{}
	for k := range env {
		keys = append(keys, k)
	}
	fmt.Println(len(keys), env["x"], env["y"])
}
