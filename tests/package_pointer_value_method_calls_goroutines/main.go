package main

import "fmt"

type Celsius float64

func (c Celsius) Fahrenheit() float64 { return float64(c)*9/5 + 32 }

type Level int

func (l Level) String() string { return [...]string{"low", "mid", "high"}[l] }

type Config struct {
	Name string
	Port int
}

func (c Config) Addr() string   { return fmt.Sprintf("%s:%d", c.Name, c.Port) }
func (c *Config) SetPort(p int) { c.Port = p }

var temp = Celsius(20)
var current = &temp
var level = Level(1)
var levelPtr = &level
var cfg = &Config{Name: "localhost", Port: 80}

func main() {
	done := make(chan bool)
	go func() { done <- true }()
	<-done
	fmt.Println(current.Fahrenheit(), levelPtr.String(), cfg.Addr())
	temp = 100
	level = 2
	cfg.SetPort(8080)
	fmt.Println(current.Fahrenheit(), levelPtr.String(), cfg.Addr())
}
