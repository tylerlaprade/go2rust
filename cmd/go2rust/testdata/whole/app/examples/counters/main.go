package main

import (
	"fmt"
	"math"
	"os"
	"os/exec"
	"strings"
	"sync"
)

type celsius float64

type requests struct {
	name   string
	served counter[int64]
	bytes  *counter[uint64]
}

func total[T ~float64 | ~int64 | ~uint64](deltas ...T) T {
	var c counter[T]
	for _, d := range deltas {
		c.Add(d)
	}
	return c.Value()
}

func main() {
	if len(os.Args) > 1 {
		addToNone()
		return
	}
	fmt.Println(total[int64](), total[uint64](), total[float64]())
	fmt.Println(total[int64](5, -7), total[int64](math.MaxInt64, 1), total[uint64](math.MaxUint64, 2))
	fmt.Println(total(0.5, 0.25, -2), total(celsius(20), 1.5), total(math.Inf(1), math.Inf(-1)))

	r := requests{name: "home", bytes: new(counter[uint64])}
	var wg sync.WaitGroup
	for range 20 {
		wg.Go(func() {
			for i := range 500 {
				r.served.Add(1)
				r.bytes.Add(uint64(i))
			}
		})
	}
	wg.Wait()
	fmt.Println(r.name, r.served.Value(), r.bytes.Value())

	add := r.served.Add
	add(-1)
	fmt.Println(r.served.Value())

	crash, err := exec.Command(os.Args[0], "crash").CombinedOutput()
	first, _, _ := strings.Cut(string(crash), "\n")
	fmt.Println(first)
	fmt.Println(err)

	defer func() { fmt.Println(recover()) }()
	var none *counter[int64]
	fmt.Println(none.Value())
}

func addToNone() {
	defer func() { fmt.Println("recovered", recover()) }()
	var none *counter[int64]
	none.Add(1)
}
