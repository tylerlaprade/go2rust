package main

import (
	"fmt"
	"strconv"
	"strings"
)

type Value interface{}

type Symbol string

type List []Value

type Builtin func(args []Value) (Value, error)

type Lambda struct {
	params []Symbol
	body   Value
	env    *Env
}

type Env struct {
	vars  map[Symbol]Value
	outer *Env
}

func (e *Env) Find(s Symbol) (*Env, bool) {
	for cur := e; cur != nil; cur = cur.outer {
		if _, ok := cur.vars[s]; ok {
			return cur, true
		}
	}
	return nil, false
}

func tokenize(s string) []string {
	s = strings.ReplaceAll(s, "(", " ( ")
	s = strings.ReplaceAll(s, ")", " ) ")
	return strings.Fields(s)
}

func parse(toks *[]string) (Value, error) {
	if len(*toks) == 0 {
		return nil, fmt.Errorf("unexpected EOF")
	}
	t := (*toks)[0]
	*toks = (*toks)[1:]
	switch t {
	case "(":
		var l List
		for len(*toks) > 0 && (*toks)[0] != ")" {
			v, err := parse(toks)
			if err != nil {
				return nil, err
			}
			l = append(l, v)
		}
		if len(*toks) == 0 {
			return nil, fmt.Errorf("missing )")
		}
		*toks = (*toks)[1:]
		return l, nil
	case ")":
		return nil, fmt.Errorf("unexpected )")
	}
	if n, err := strconv.ParseFloat(t, 64); err == nil {
		return n, nil
	}
	return Symbol(t), nil
}

func eval(x Value, env *Env) (Value, error) {
	switch v := x.(type) {
	case Symbol:
		e, ok := env.Find(v)
		if !ok {
			return nil, fmt.Errorf("undefined: %s", v)
		}
		return e.vars[v], nil
	case float64:
		return v, nil
	case List:
		if len(v) == 0 {
			return v, nil
		}
		if head, ok := v[0].(Symbol); ok {
			switch head {
			case "if":
				c, err := eval(v[1], env)
				if err != nil {
					return nil, err
				}
				if b, ok := c.(bool); ok && !b {
					return eval(v[3], env)
				}
				return eval(v[2], env)
			case "define":
				val, err := eval(v[2], env)
				if err != nil {
					return nil, err
				}
				env.vars[v[1].(Symbol)] = val
				return nil, nil
			case "lambda":
				var ps []Symbol
				for _, p := range v[1].(List) {
					ps = append(ps, p.(Symbol))
				}
				return &Lambda{ps, v[2], env}, nil
			}
		}
		f, err := eval(v[0], env)
		if err != nil {
			return nil, err
		}
		args := make([]Value, 0, len(v)-1)
		for _, a := range v[1:] {
			av, err := eval(a, env)
			if err != nil {
				return nil, err
			}
			args = append(args, av)
		}
		switch fn := f.(type) {
		case Builtin:
			return fn(args)
		case *Lambda:
			inner := &Env{map[Symbol]Value{}, fn.env}
			for i, p := range fn.params {
				inner.vars[p] = args[i]
			}
			return eval(fn.body, inner)
		default:
			return nil, fmt.Errorf("not a function: %v", f)
		}
	}
	return nil, fmt.Errorf("bad expr %T", x)
}

func num2(f func(a, b float64) Value) Builtin {
	return func(args []Value) (Value, error) {
		a, ok1 := args[0].(float64)
		b, ok2 := args[1].(float64)
		if !ok1 || !ok2 {
			return nil, fmt.Errorf("expected numbers, got %v", args)
		}
		return f(a, b), nil
	}
}

func show(v Value) string {
	switch x := v.(type) {
	case List:
		parts := make([]string, len(x))
		for i, e := range x {
			parts[i] = show(e)
		}
		return "(" + strings.Join(parts, " ") + ")"
	case *Lambda:
		return fmt.Sprintf("<lambda/%d>", len(x.params))
	case nil:
		return "nil"
	}
	return fmt.Sprint(v)
}

func main() {
	global := &Env{map[Symbol]Value{
		"+":    num2(func(a, b float64) Value { return a + b }),
		"-":    num2(func(a, b float64) Value { return a - b }),
		"*":    num2(func(a, b float64) Value { return a * b }),
		"<":    num2(func(a, b float64) Value { return a < b }),
		"list": Builtin(func(args []Value) (Value, error) { return List(args), nil }),
	}, nil}
	progs := []string{
		"(define fact (lambda (n) (if (< n 2) 1 (* n (fact (- n 1))))))",
		"(fact 10)",
		"(define make-adder (lambda (x) (lambda (y) (+ x y))))",
		"(define add5 (make-adder 5))",
		"(add5 37)",
		"(list 1 (list 2 3) (+ 1 1.5))",
		"(undefined 1)",
		"(+ 1 (list))",
		"(fact",
		"make-adder",
		"(1 2)",
	}
	for _, p := range progs {
		toks := tokenize(p)
		ast, err := parse(&toks)
		if err != nil {
			fmt.Println("parse error:", err)
			continue
		}
		res, err := eval(ast, global)
		if err != nil {
			fmt.Println("error:", err)
			continue
		}
		fmt.Println(show(res))
	}
}
