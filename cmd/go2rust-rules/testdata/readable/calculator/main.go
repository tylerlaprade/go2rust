package main

import (
	"fmt"
	"strconv"
	"strings"
)

type Kind uint8

const (
	Number Kind = iota
	Operator
	Open
	Close
	End
)

type Token struct {
	Kind Kind
	Text string
	At   int
}

type SyntaxError struct {
	At      int
	Message string
}

func (e *SyntaxError) Error() string {
	return fmt.Sprintf("column %d: %s", e.At+1, e.Message)
}

type Node interface {
	Eval(vars map[string]float64) float64
	String() string
}

type (
	Literal  float64
	Variable string
	Binary   struct {
		Op          byte
		Left, Right Node
	}
)

func (n Literal) Eval(map[string]float64) float64       { return float64(n) }
func (n Variable) Eval(vars map[string]float64) float64 { return vars[string(n)] }

func (n *Binary) Eval(vars map[string]float64) float64 {
	left, right := n.Left.Eval(vars), n.Right.Eval(vars)
	switch n.Op {
	case '+':
		return left + right
	case '-':
		return left - right
	case '*':
		return left * right
	case '/':
		return left / right
	}
	panic("unknown operator " + string(n.Op))
}

func (n Literal) String() string  { return strconv.FormatFloat(float64(n), 'g', -1, 64) }
func (n Variable) String() string { return string(n) }
func (n *Binary) String() string  { return fmt.Sprintf("(%v %c %v)", n.Left, n.Op, n.Right) }

func tokenize(input string) (tokens []Token) {
	for i := 0; i < len(input); {
		start := i
		switch c := input[i]; {
		case c == ' ':
			i++
			continue
		case strings.IndexByte("+-*/", c) >= 0:
			i++
			tokens = append(tokens, Token{Operator, input[start:i], start})
		case c == '(':
			i++
			tokens = append(tokens, Token{Open, "(", start})
		case c == ')':
			i++
			tokens = append(tokens, Token{Close, ")", start})
		default:
			for i < len(input) && !strings.ContainsRune(" +-*/()", rune(input[i])) {
				i++
			}
			tokens = append(tokens, Token{Number, input[start:i], start})
		}
	}
	return append(tokens, Token{Kind: End, At: len(input)})
}

type Parser struct {
	tokens []Token
	pos    int
}

func (p *Parser) next() Token {
	token := p.tokens[p.pos]
	if token.Kind != End {
		p.pos++
	}
	return token
}

var precedence = map[string]int{"+": 1, "-": 1, "*": 2, "/": 2}

// expression parses operators that bind at least as tightly as least.
func (p *Parser) expression(least int) (Node, error) {
	left, err := p.operand()
	if err != nil {
		return nil, err
	}
	for {
		token := p.tokens[p.pos]
		rank := precedence[token.Text]
		if token.Kind != Operator || rank < least {
			return left, nil
		}
		p.next()
		// rank+1 makes operators of equal rank group to the left.
		right, err := p.expression(rank + 1)
		if err != nil {
			return nil, err
		}
		left = &Binary{Op: token.Text[0], Left: left, Right: right}
	}
}

func (p *Parser) operand() (Node, error) {
	switch token := p.next(); token.Kind {
	case Number:
		if value, err := strconv.ParseFloat(token.Text, 64); err == nil {
			return Literal(value), nil
		}
		return Variable(token.Text), nil
	case Open:
		inner, err := p.expression(1)
		if err != nil {
			return nil, err
		}
		if closing := p.next(); closing.Kind != Close {
			return nil, &SyntaxError{closing.At, "expected )"}
		}
		return inner, nil
	default:
		return nil, &SyntaxError{token.At, fmt.Sprintf("unexpected %q", token.Text)}
	}
}

func parse(input string) (Node, error) {
	p := &Parser{tokens: tokenize(input)}
	node, err := p.expression(1)
	if err == nil && p.tokens[p.pos].Kind != End {
		err = &SyntaxError{p.tokens[p.pos].At, "trailing input"}
	}
	return node, err
}

func main() {
	vars := map[string]float64{"x": 4, "rate": 0.5}
	for _, input := range []string{
		"1 + 2 * 3",
		"(1 + 2) * x - 10 / 4",
		"x * rate / 0",
		"2 * (3 + ",
		"7 )",
	} {
		node, err := parse(input)
		if err != nil {
			fmt.Printf("%-22s %v\n", input, err)
			continue
		}
		fmt.Printf("%-22s %v = %g\n", input, node, node.Eval(vars))
	}
}
