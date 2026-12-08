package main

import (
	"errors"
	"fmt"
)

type Job struct{ ID int }

func main() {
	jobs := make(chan *Job, 3)
	jobs <- &Job{1}
	jobs <- nil
	close(jobs)
	for j := range jobs {
		if j == nil {
			fmt.Println("sentinel")
			continue
		}
		fmt.Println("job", j.ID)
	}
	errs := make(chan error, 2)
	errs <- nil
	errs <- errors.New("bad")
	fmt.Println(<-errs, <-errs)
	arrs := make(chan *[3]int, 1)
	arrs <- nil
	fmt.Println(<-arrs == nil)
	fns := make(chan func() int, 1)
	fns <- nil
	fmt.Println(<-fns == nil)
	ms := make(chan map[string]int, 1)
	ms <- nil
	fmt.Println(len(<-ms))
	var anys = make(chan any, 1)
	anys <- nil
	fmt.Println(<-anys)
}
