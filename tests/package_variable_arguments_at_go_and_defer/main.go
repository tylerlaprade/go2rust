// A go or defer statement evaluates a package-level variable argument at
// the statement, as any other argument: a channel, a number, a string, a
// struct and a pointer each are what the statement saw.
package main

import "fmt"

var results chan int
var total int
var name = "start"

type config struct{ level int }

var cfg = config{1}
var cfgPtr = &config{2}

func worker(ch chan int, n int) { ch <- n * n }

func show(tag string, n int, c config, p *config) {
	fmt.Println(tag, n, c.level, p.level)
}

func main() {
	results = make(chan int)
	go worker(results, 3)
	fmt.Println(<-results)
	done := make(chan bool)
	go func() {
		total += 5
		done <- true
	}()
	<-done
	fmt.Println(total)
	defer fmt.Println("deferred:", total, name)
	defer show("show", total, cfg, cfgPtr)
	total = 100
	name = "changed"
	cfg.level = 10
	cfgPtr.level = 20
	cfgPtr = &config{30}
	old := results
	results = make(chan int, 1)
	go worker(old, 4)
	fmt.Println(<-old)
}
