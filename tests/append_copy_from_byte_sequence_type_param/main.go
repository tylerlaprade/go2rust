package main

import "fmt"

func add[B []byte | string](dst []byte, src B) []byte {
	dst = append(dst, src[1:]...)
	buf := make([]byte, 2)
	n := copy(buf, src)
	return append(dst, buf[:n]...)
}

func main() {
	fmt.Println(string(add([]byte("x"), "hello")))
	fmt.Println(string(add([]byte("y"), []byte("world"))))
}
