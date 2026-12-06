// In a program with goroutines: rand.N of a defined integer type: time.Duration for jitter, a type of the
// program with and without a String method, an explicit type argument, a
// call whose result is dropped, and %T of the result, which keeps its type.
// rand.N stays a Rust generic, which a defined integer cannot instantiate,
// so the call is of rand.N of the underlying type, converted (#658).
package main

import (
	"fmt"
	"math/rand/v2"
	"sync"
	"time"
)

type Score int32

type Level uint8

func (l Level) String() string { return fmt.Sprintf("L%d", uint8(l)) }

func jitter(base time.Duration) time.Duration {
	return base + rand.N(base/2)
}

func main() {
	ok := true
	for i := 0; i < 200; i++ {
		d := rand.N(3 * time.Second)
		s := rand.N(Score(50))
		l := rand.N[Level](4)
		j := jitter(100 * time.Millisecond)
		if d < 0 || d >= 3*time.Second || s < 0 || s >= 50 || l >= 4 || j < 100*time.Millisecond || j >= 150*time.Millisecond {
			ok = false
		}
	}
	results := make([]bool, 3)
	var wg sync.WaitGroup
	for i := range results {
		wg.Add(1)
		go func() {
			defer wg.Done()
			d := jitter(time.Duration(i+1) * time.Second)
			results[i] = d >= time.Duration(i+1)*time.Second && d < time.Duration(i+1)*1500*time.Millisecond
		}()
	}
	wg.Wait()
	fmt.Println(results)
	rand.N(Score(3))
	var l Level = rand.N(Level(1))
	fmt.Println(ok, l, fmt.Sprintf("%T %T", rand.N(time.Hour), rand.N(Score(2))))
}
