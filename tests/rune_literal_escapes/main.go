package main

import "fmt"

// A rune literal's escape gives the rune it names: '\xca' and '\377' are
// U+00CA and U+00FF, not the bytes 0xca and 0xff, which are no UTF-8 text.

const high = '\xFE'

func main() {
	fmt.Println(' ', 'a', 'ä', '本', '\a', '\b', '\f', '\n', '\r', '\t', '\v', '\\', '\'')
	fmt.Println('\000', '\123', '\377', '\x00', '\xca', '\xFE', 'ģ', '몾', '\U0010FFFF', '\U000ebabe')
	var sum uint64 = ' ' + 'a' + 'ä' + '本' + '\a' + '\b' + '\f' + '\n' + '\r' + '\t' + '\v' + '\\' + '\'' +
		'\000' + '\123' + '\x00' + '\xca' + '\xFE' + 'ģ' + '몾' + '\U0010FFFF' + '\U000ebabe'
	fmt.Println(sum == 0x20e213, high, string(rune('\xe9')))
	var b byte = '\xff'
	fmt.Println(b, []rune{'\x80', '\200'})
}
