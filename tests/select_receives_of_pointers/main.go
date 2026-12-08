package main

import "fmt"

type Job struct{ ID int }

func tryTake(c chan *Job) (*Job, bool) {
	select {
	case j := <-c:
		return j, true
	default:
		return nil, false
	}
}

func take2(c chan *int) (v *int, ok bool) {
	select {
	case r := <-c:
		return r, true
	default:
		return v, false
	}
}

func main() {
	c := make(chan *Job, 1)
	j0, ok0 := tryTake(c)
	c <- &Job{7}
	j, ok := tryTake(c)
	fmt.Println(j0 == nil, ok0, j.ID, ok)
	ci := make(chan *int, 1)
	n := 5
	ci <- &n
	p, ok := take2(ci)
	*p = 6
	fmt.Println(n, ok)
	jobs := make(chan *Job, 2)
	jobs <- &Job{1}
	jobs <- &Job{2}
	close(jobs)
	for {
		select {
		case jb, more := <-jobs:
			if !more {
				fmt.Println("done")
				return
			}
			jb.ID *= 10
			fmt.Println(jb.ID)
		}
	}
}
