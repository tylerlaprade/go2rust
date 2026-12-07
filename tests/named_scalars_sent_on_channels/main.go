// Values of defined number, bool and string types sent on channels: a
// method's or function's result, a variable, a field and an expression,
// each sent as a copy, in a send statement or a select's send case.
package main

import "fmt"

type Seat int

type Name string

type Open bool

type Price float64

type Hall struct {
	next  Seat
	name  Name
	open  Open
	price Price
}

func (h *Hall) Book() Seat  { h.next++; return h.next }
func (h Hall) Peek() Seat   { return h.next }
func (h Hall) IsOpen() Open { return h.open }
func (h *Hall) Cost() Price { return h.price * 2 }
func firstSeat() Seat       { return 5 }
func label() Name           { return "main" }

func main() {
	h := &Hall{name: "east", open: true, price: 1.5}
	seats := make(chan Seat, 8)
	seats <- h.Book()
	seats <- h.Peek()
	seats <- firstSeat()
	s := h.Book()
	seats <- s
	seats <- h.next
	seats <- s + 10
	s++
	select {
	case seats <- s:
	default:
		fmt.Println("full")
	}
	close(seats)
	for s := range seats {
		fmt.Print(s, " ")
	}
	fmt.Println(s)

	names := make(chan Name, 3)
	names <- label()
	names <- h.name
	n := label() + "!"
	names <- n
	fmt.Println(<-names, <-names, <-names)

	flags := make(chan Open, 2)
	flags <- h.IsOpen()
	flags <- !h.open
	prices := make(chan Price, 2)
	prices <- h.Cost()
	prices <- h.price
	fmt.Println(<-flags, <-flags, <-prices, <-prices)
}
