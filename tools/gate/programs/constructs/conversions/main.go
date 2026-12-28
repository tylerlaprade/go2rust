package main

import "fmt"

type celsius float64

type fahrenheit float64

func (c celsius) inFahrenheit() fahrenheit {
	return fahrenheit(c*9/5 + 32)
}

func main() {
	big, most := 300, uint32(1<<32-1)
	fmt.Println(uint8(big), int8(big), most+1)
	price, cold := 3.99, celsius(-3.99)
	fmt.Println(int(price), int(cold), float64(big)/7, big/7)
	fmt.Println(celsius(100).inFahrenheit(), float32(0.1), float64(float32(0.1)))

	word := "héllo"
	fmt.Println([]byte(word), []rune(word), string([]rune(word)[1]), string(rune(65)))

	flags := 0b1010
	fmt.Println(flags&^2, flags|1, flags^3, flags<<2, flags>>1, ^flags)
	flags &^= 8
	flags <<= 1
	fmt.Println(flags, min(3, 1, 2), max(2.5, 1))

	z := complex(1, 2)
	fmt.Println(z*z, real(z), imag(z), z == 1+2i)

	small := 10.0
	small /= 4
	fmt.Println(small, -small, 1e3)
}
