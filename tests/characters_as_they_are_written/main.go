package main

import "fmt"

const (
	Dot        = '.'
	Plus  byte = '+'
	Wide       = 'é'
	Big        = '😀'
	Quote      = '\''
)

type Grade byte

type Letter rune

type Token struct {
	Op    byte
	Class rune
	Rank  Grade
}

const Top Grade = 'A'

func kind(r rune) string {
	switch r {
	case '.', ',':
		return "mark"
	case '\'', '"', '\\':
		return "quote"
	case '\n', '\t', '\r', '\x00', '\a':
		return "control"
	case '(', ')', '[', ']', '{', '}':
		return "bracket"
	case '\u200b', '\u202e', '\u0301', '\ufeff':
		return "unseen"
	}
	if r >= 'a' && r <= 'z' || 'A' <= r && r <= 'Z' {
		return "letter"
	}
	if r-'0' < 10 && r >= '0' {
		return fmt.Sprint("digit ", r-'0', '9'-r)
	}
	return "other"
}

func upper(b byte) byte {
	if 'a' <= b && b <= 'z' {
		b -= 'a' - 'A'
	}
	return b
}

func shifts(n uint) (rune, byte) {
	return 'a' << n, 'a' >> n
}

func pick[T byte | rune](v T) bool {
	return v == 'x' || v < 'b'
}

func main() {
	for _, r := range ".'\"\\\n\x00\a(}\u200b\u202e\u0301\ufeffqQ7é" {
		fmt.Println(int(r), kind(r))
	}
	fmt.Println(Dot, Plus, Wide, Big, Quote, Top)

	t := Token{Op: '-', Class: 'é', Rank: 'B'}
	t.Op, t.Rank = '\xff', 'C'
	t.Class += 'b' - 'a'
	fmt.Println(t, t.Rank > Top, t.Op == '\xff', t.Op != '\'')

	var letter Letter = 'z'
	letter -= 'a'
	fmt.Println(letter, letter < 'z', -'a', ^'a', +'a', !('a' < 'b'))

	var count int = 'a'
	var small int8 = '~'
	var wide uint64 = '😀'
	var real float64 = 'a'
	var any interface{} = 'a'
	fmt.Println(count, small, wide, real, any, any == 'a')

	table := [128]bool{'a': true, '(': true, '\\': true}
	seen := map[rune]int{'a': 1, '\'': 2, ')': 3}
	seen[')']++
	seen['}'] = 'b'
	fmt.Println(table['a'], table['('], table['b'], seen['\''], seen[')'], seen['}'], len(seen))

	fmt.Println(string(upper('q')), string(upper('Q')), string([]byte{'(', ')', '"', '\''}), string([]rune{'é', '😀', '('}))
	fmt.Println(shifts(1))
	fmt.Println(pick('x'), pick(byte('a')), pick('y'))
	fmt.Println(append([]byte("a"), 'b', '\n', '\''), rune('a')*2, 'a'%7, 'a'/7, ('a'))
	func(b byte, r rune) {
		defer fmt.Println("deferred", b, r)
	}('}', ')')
}
