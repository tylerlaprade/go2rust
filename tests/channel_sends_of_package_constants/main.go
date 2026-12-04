package main

import "fmt"

const (
	ready   = "ready"
	done    = "done"
	retries = 3
	ratio   = 0.5
	enabled = true
)

type Status string

const Failed Status = "failed"

func worker(out chan<- string, counts chan<- int) {
	out <- ready
	counts <- retries
	out <- done
}

func main() {
	out := make(chan string, 4)
	counts := make(chan int, 2)
	go worker(out, counts)
	fmt.Println(<-out, <-counts, <-out)

	statuses := make(chan Status, 1)
	statuses <- Failed
	fmt.Println(<-statuses)

	floats := make(chan float64, 1)
	flags := make(chan bool, 1)
	floats <- ratio
	flags <- enabled
	fmt.Println(<-floats, <-flags)

	select {
	case out <- done:
		fmt.Println("sent", <-out)
	default:
		fmt.Println("full")
	}
}
