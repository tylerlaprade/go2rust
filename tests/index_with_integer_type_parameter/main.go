package main

import "fmt"

type offset interface {
	int | int8 | int16 | int32 | int64 | uint | uint8 | uint16 | uint32 | uint64
}

func at[I offset](data []byte, i I) byte {
	return data[i]
}

func pair[I offset](data []byte, i I) uint16 {
	data = data[i : i+2]
	return uint16(data[0]) | uint16(data[1])<<8
}

func put[I offset](data []byte, i I, value byte) {
	data[i] = value
}

func main() {
	data := []byte{1, 2, 3, 4, 5}
	fmt.Println(at(data, 1), at(data, int32(2)), at(data, uint8(4)))
	fmt.Println(pair(data, 0), pair(data, int64(3)))
	put(data, uint16(3), 9)
	fmt.Println(data)
}
