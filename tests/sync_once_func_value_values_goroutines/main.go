package main

import (
	"fmt"
	"strings"
	"sync"
)

var loadConfig = sync.OnceValue(func() map[string]string {
	fmt.Println("loading config")
	return map[string]string{"env": "prod"}
})

var parsePort = sync.OnceValues(func() (int, error) {
	fmt.Println("parsing port")
	return 8080, nil
})

func main() {
	initOnce := sync.OnceFunc(func() { fmt.Println("init ran") })
	initOnce()
	initOnce()
	fmt.Println(loadConfig()["env"], loadConfig()["env"])
	p, err := parsePort()
	p2, _ := parsePort()
	fmt.Println(p, err, p2)
	upper := sync.OnceValue(func() string { return strings.ToUpper("once") })
	var wg sync.WaitGroup
	results := make([]string, 4)
	for i := range results {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			results[i] = upper()
		}(i)
	}
	wg.Wait()
	fmt.Println(results)
}
