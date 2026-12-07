package main

import (
	"fmt"
	"sort"
	"strings"
	"sync"

	"example.com/otherpkgvarsgo/app"
	"example.com/otherpkgvarsgo/conf"
)

func grow(m map[string]int) { m["grown"] = 1 }

var local = &conf.Settings{Level: 2, Name: "local"}

func main() {
	var wg sync.WaitGroup
	var mu sync.Mutex
	wg.Add(1)
	go func() {
		defer wg.Done()
		app.Setup()
	}()
	wg.Wait()
	for _, name := range []string{"up", "low"} {
		wg.Add(1)
		go func() {
			defer wg.Done()
			mu.Lock()
			defer mu.Unlock()
			if name == "up" {
				conf.Register(name, strings.ToUpper)
			} else {
				conf.Register(name, strings.ToLower)
			}
		}()
	}
	wg.Wait()
	sort.Strings(conf.Names)
	conf.Names = append(conf.Names, "main")
	conf.Count *= 10
	conf.Prefix = "$ "
	conf.Hook = strings.ToUpper
	conf.Limits["main"] = 7
	grow(conf.Limits)
	shared := conf.Limits
	shared["shared"] = 2
	fmt.Println(conf.Names, conf.Count, conf.Debug, conf.Limits, conf.Current.Level, conf.Show("hi"))

	d := conf.Default
	done := make(chan bool)
	go func() {
		d.Level = 8080
		done <- true
	}()
	<-done
	fmt.Println(conf.Default.Level, conf.Default.Name, *conf.Default)
	conf.Default = &conf.Settings{Name: "replaced"}
	fmt.Println(d.Name, conf.Default.Name, conf.Default.Level)
	var shown, own fmt.Stringer = conf.Default, local
	fmt.Println(shown, own.String())

	var keys []string
	for k, h := range conf.Handlers {
		keys = append(keys, k+"="+h("Mix"))
	}
	sort.Strings(keys)
	fmt.Println(keys, len(conf.Limits))

	conf.Limits = map[string]int{"x": 1}
	conf.Names, conf.Count = nil, 0
	conf.Hook = nil
	fmt.Println(conf.Names == nil, conf.Count, conf.Limits, conf.Show("bye"))
}
