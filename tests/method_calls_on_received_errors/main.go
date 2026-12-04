package main

import (
	"errors"
	"fmt"
	"strings"
	"sync"
)

var ErrRetry = errors.New("retry later")

type StatusError struct{ Code int }

func (e *StatusError) Error() string { return fmt.Sprintf("status %d", e.Code) }

func fetch(id int, errc chan<- error, wg *sync.WaitGroup) {
	defer wg.Done()
	switch {
	case id%3 == 0:
		errc <- &StatusError{500 + id}
	case id%2 == 0:
		errc <- fmt.Errorf("fetch %d: %w", id, ErrRetry)
	default:
		errc <- errors.New("fetch failed")
	}
}

func main() {
	errc := make(chan error, 6)
	var wg sync.WaitGroup
	for id := 1; id <= 6; id++ {
		wg.Add(1)
		go fetch(id, errc, &wg)
	}
	wg.Wait()
	close(errc)
	var msgs []string
	for len(errc) > 0 {
		msgs = append(msgs, strings.ToUpper((<-errc).Error()))
	}
	fmt.Println(len(msgs))
	counts := map[string]int{}
	for _, m := range msgs {
		counts[strings.Fields(m)[0]]++
	}
	fmt.Println(counts)

	single := make(chan error, 1)
	single <- &StatusError{404}
	fmt.Println((<-single).Error(), len((<-errc2()).Error()))
}

func errc2() chan error {
	c := make(chan error, 1)
	c <- ErrRetry
	return c
}
