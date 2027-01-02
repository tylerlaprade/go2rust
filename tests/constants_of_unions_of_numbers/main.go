package main

import "fmt"

func big[T ~uint | ~uint64](x T) T               { return x + (1<<63 + 1) }
func conv[T ~uint | ~uint64](x T) T              { return x ^ (1<<64 - 1) }
func cx[T ~complex64 | ~complex128](x T) T       { return x*2i + T(1+3i) + 0.5 }
func cmp[T ~uint | ~uint64](x T) bool            { return x == 1<<63+1 }
func fl[T ~float32 | ~float64](x T) T            { return x + T(0.1) + T(1+0i) + 0.1 }
func in[T ~int8 | ~int64](x T) T                 { return x + T(3+0i) + T('a') + T(2.0) }
func mix[T ~int8 | ~float32 | ~complex64](x T) T { return x + T(3+0i) + 1 }

func narrow[T ~float32 | ~float64](x T) T { return x + (1 + 0x1p-24 + 0x1p-60) }

func turn[T ~complex64 | ~complex128](x T) T { return x * (1 + (1+0x1p-24+0x1p-60)*1i) }

type single float32

const nearTie = 1 + 0x1p-24 + 0x1p-54

func converted[T ~float32 | ~float64]() T { return T(nearTie) }

func returned[T ~float32 | ~float64]() T { return nearTie }

func convertedPair[T ~complex64 | ~complex128]() T { return T(nearTie * 1i) }

func returnedPair[T ~complex64 | ~complex128]() T { return nearTie * 1i }

func convertedWhole[T ~uint64 | ~float32]() T { return T(1<<53 + 1<<29 + 1) }

func main() {
	fmt.Println(converted[float32](), returned[float32](), converted[float64](), returned[float64]())
	fmt.Println(convertedPair[complex64](), returnedPair[complex64](), convertedPair[complex128]())
	fmt.Println(convertedWhole[float32](), convertedWhole[uint64]())
	fmt.Println(narrow(float32(0)), narrow(single(0)) == 1, narrow(0.0) == 1)
	fmt.Println(turn(complex64(1)) == 1+1i, turn(complex128(1)) == 1+1i)
	fmt.Println(big(uint(0)), conv(uint64(0)), cmp(uint(1<<63)), cmp(uint(1<<63+1)))
	fmt.Println(cx(complex64(1)), cx(1i), fl(float32(1)), fl(1.0), in(int8(1)), in(int64(1)))
	fmt.Println(mix(int8(1)), mix(float32(1)), mix(complex64(1)))
}
