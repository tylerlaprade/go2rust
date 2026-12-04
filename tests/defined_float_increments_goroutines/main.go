package main

import "fmt"

type Celsius float64

type Meters float32

type Reading struct {
	Temp Celsius
}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	var c Celsius = 1.5
	c++
	c += 2
	c--
	var d Meters = 0.5
	d++
	temps := []Celsius{1, 2}
	temps[0]++
	temps[1]--
	byCity := map[string]Celsius{"oslo": -3}
	byCity["oslo"]++
	r := Reading{Temp: 20}
	r.Temp++
	p := &r
	p.Temp++
	fmt.Println(c, d, temps, byCity, r.Temp)
}
