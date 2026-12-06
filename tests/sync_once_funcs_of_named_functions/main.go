// sync.OnceFunc, OnceValue and OnceValues of a named function, at package
// level as hash/crc64 builds its tables and in a function, run it once.
package main

import (
	"fmt"
	"strconv"
	"sync"
)

var builds int

func buildTables() {
	builds++
	fmt.Println("building tables, build", builds)
}

var buildTablesOnce = sync.OnceFunc(buildTables)

func loadConfig() string {
	fmt.Println("loading config")
	return "debug=true"
}

func parsePort() (int, error) {
	fmt.Println("parsing port")
	return strconv.Atoi("8080")
}

func parseBad() (int, error) {
	fmt.Println("parsing bad")
	return strconv.Atoi("eighty")
}

func main() {
	buildTablesOnce()
	buildTablesOnce()
	fmt.Println("builds:", builds)

	config := sync.OnceValue(loadConfig)
	fmt.Println(config(), config())

	port := sync.OnceValues(parsePort)
	p, err := port()
	fmt.Println(p, err)
	p2, err2 := port()
	fmt.Println(p2, err2)

	bad := sync.OnceValues(parseBad)
	if _, err := bad(); err != nil {
		fmt.Println(err)
	}
	if _, err := bad(); err != nil {
		fmt.Println(err)
	}

	again := sync.OnceFunc(buildTables)
	again()
	again()
	fmt.Println("builds:", builds)
}
