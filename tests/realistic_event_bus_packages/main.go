// A realistic program in three packages: events delivers topics to
// handlers through its Handler interface, and handlers has a counter, a
// limiter and a func type that satisfy it without importing events. main
// wires them together, publishes, and reads back what each handler saw.
package main

import (
	"fmt"

	"example.com/eventbus/events"
	"example.com/eventbus/handlers"
)

func main() {
	bus := events.NewBus()
	c := handlers.NewCounter()
	lim := &handlers.Limiter{Max: 10}
	calls := 0
	f := handlers.Func(func(topic string, data map[string]int) error {
		calls++
		return nil
	})
	bus.Subscribe("orders", c, lim)
	bus.Subscribe("refunds", c, f)
	var h events.Handler = lim
	bus.Subscribe("audit", h)

	fmt.Println(bus.Publish("orders", map[string]int{"apples": 3, "pears": 2}))
	fmt.Println(bus.Publish("orders", map[string]int{"apples": 9, "plums": 4}))
	fmt.Println(bus.Publish("refunds", map[string]int{"apples": -1}))
	fmt.Println(bus.Publish("audit", map[string]int{"x": 11}))
	fmt.Println(bus.Publish("nobody", nil))

	fmt.Println(c.Counts, lim.Seen, calls)
	for _, line := range c.Lines {
		fmt.Println(line)
	}
	for _, err := range bus.Errors() {
		fmt.Println(err)
	}
	fmt.Println(bus.Topics())
	switch v := h.(type) {
	case *handlers.Counter:
		fmt.Println("counter", v.Name())
	case *handlers.Limiter:
		fmt.Println("limiter", v.Max)
	}
}
