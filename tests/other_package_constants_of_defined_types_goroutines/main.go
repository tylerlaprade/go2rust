package main

import (
	"fmt"
	"strings"
	"sync"

	"example.com/otherpkgconstsgo/units"
)

type price struct {
	cents    int
	currency units.Currency
}

func kind(v any) string {
	switch x := v.(type) {
	case units.Currency:
		return "Currency:" + string(x)
	case units.Flag:
		return "Flag:" + x.String()
	case units.Ratio:
		return fmt.Sprint("Ratio:", float64(x))
	}
	return "other"
}

func main() {
	results := make(chan units.Currency, 2)
	go func() { results <- units.USD }()
	c := <-results
	fmt.Println(c, units.Label(units.EUR), units.Label(units.Default), units.Width())

	p := price{cents: 250, currency: units.EUR}
	totals := map[units.Currency]int{units.USD: 1}
	var mu sync.Mutex
	var wg sync.WaitGroup
	for i := 0; i < 2; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			defer mu.Unlock()
			totals[units.EUR] += p.cents / 2
		}()
	}
	wg.Wait()
	fmt.Println(p.currency, totals[units.USD], totals[units.EUR], c == units.USD, units.EUR < units.USD)

	list := []units.Currency{units.USD, units.EUR, "GBP"}
	fmt.Println(list, len(units.EUR), len(units.Default), units.Default[1], string(units.Default[4:]), strings.ToLower(string(units.EUR)))
	for i, r := range units.EUR {
		fmt.Print(i, string(r), " ")
	}
	fmt.Println()

	switch c {
	case units.EUR:
		fmt.Println("euro")
	case units.USD:
		fmt.Println("dollar")
	}
	fmt.Printf("%s|%q|%v|%v|%v|%.2f\n", units.USD, units.EUR, units.On, !units.On, units.Half*2, units.Half)
	kinds := make(chan string)
	go func() {
		for _, v := range []any{units.EUR, units.On, units.Half, "EUR"} {
			kinds <- kind(v)
		}
		close(kinds)
	}()
	for k := range kinds {
		fmt.Print(k, " ")
	}
	fmt.Println()

	flag := units.On
	ratio := units.Half + 1
	var more []units.Currency
	more = append(more, units.EUR, units.USD+"!")
	fmt.Println(flag, ratio, more, units.EUR+"x" == "EURx")
}
