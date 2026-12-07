package main

import (
	"fmt"
	"sort"
	"strings"

	"example.com/otherpkgvars/app"
	"example.com/otherpkgvars/conf"
)

func grow(m map[string]int) { m["grown"] = 1 }

var local = &conf.Settings{Level: 2, Name: "local"}

func main() {
	app.Setup()
	conf.Register("up", strings.ToUpper)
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
	d.Level = 8080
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
