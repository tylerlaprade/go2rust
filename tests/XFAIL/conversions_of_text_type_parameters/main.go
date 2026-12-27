package main

import "fmt"

type name string

type runes []rune

type octets []byte

func contains[T string | []rune](r rune, s T) bool {
	for _, c := range []rune(s) {
		if c == r {
			return true
		}
	}
	return false
}

func upperFirst[T ~string | ~[]rune](s T) string {
	rs := []rune(s)
	rs[0] -= 'a' - 'A'
	return string(rs) + " from " + string(s)
}

func fromRunes[T ~string | ~[]rune](rs []rune) T {
	t := T(rs)
	rs[0] = '#'
	return t
}

func fromString[T ~string | ~[]rune](s string) (T, int) {
	t := T(s)
	return t, len(t)
}

func dashFirst[T ~string | ~[]byte](s T) string {
	bs := []byte(s)
	bs[0] = '-'
	return string(bs) + " from " + string(s)
}

func fromBytes[T ~string | ~[]byte](bs []byte) T {
	t := T(bs)
	bs[0] = '#'
	return t
}

func isNil[T ~string | ~[]byte](s T) bool {
	return []byte(s) == nil
}

func between[T, U ~string | ~[]byte](v T) U { return U(v) }

func betweenRunes[T, U ~string | ~[]rune](v T) U { return U(v) }

func same[T ~string | ~[]byte](v T) T { return T(v) }

func sameList[T ~[]int | ~[2]int](v T) T { return T(v) }

func main() {
	fmt.Println(contains('é', "café"), contains('x', "café"))
	fmt.Println(contains('é', []rune("café")), contains('x', []rune("café")))

	fmt.Println(upperFirst("élan"), upperFirst(name("abc")))
	shared := runes("abc")
	fmt.Println(upperFirst(shared), string(shared))

	fmt.Println(fromRunes[string]([]rune("één")), fromRunes[name]([]rune("two")))
	fmt.Println(string(fromRunes[[]rune]([]rune("één"))), string(fromRunes[runes]([]rune("two"))))

	s, n := fromString[name]("één")
	fmt.Println(s, n)
	rs, n := fromString[runes]("één")
	fmt.Println(string(rs), n)

	fmt.Println(dashFirst("abc"), dashFirst(name("abc")))
	bytes := octets("abc")
	fmt.Println(dashFirst(bytes), string(bytes))
	fmt.Println(fromBytes[string]([]byte("abc")), fromBytes[name]([]byte("abc")))
	fmt.Println(string(fromBytes[[]byte]([]byte("abc"))), string(fromBytes[octets]([]byte("abc"))))
	fmt.Println(isNil(""), isNil([]byte{}), isNil([]byte(nil)), isNil(octets(nil)))

	text := []byte("abc")
	again, copied := between[[]byte, octets](text), between[[]byte, name](text)
	again[0] = '#'
	fmt.Println(string(text), copied, string(between[name, []byte](copied)), between[string, name]("x"))
	fmt.Println(between[[]byte, octets](nil) == nil, between[string, octets]("") == nil)

	letters := []rune("één")
	list, word := betweenRunes[[]rune, runes](letters), betweenRunes[[]rune, name](letters)
	list[0] = '#'
	fmt.Println(string(letters), word, string(betweenRunes[name, runes](word)), betweenRunes[runes, []rune](nil) == nil)
	fmt.Println(betweenRunes[string, name]("a\xffb") == "a\xffb", same("same"), string(same(text)), sameList([2]int{1, 2}), sameList([]int{3}))
}
