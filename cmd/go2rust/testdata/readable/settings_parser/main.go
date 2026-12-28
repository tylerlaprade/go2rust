package main

import (
	"errors"
	"fmt"
	"strconv"
	"strings"
	"time"
)

type Settings struct {
	Host string
	// Port is where the server listens. Zero picks a free one.
	Port    int
	Debug   bool
	Timeout time.Duration
	Tags    []string
}

type LineError struct {
	Line int
	Err  error
}

func (e LineError) Error() string { return "line " + strconv.Itoa(e.Line) + ": " + e.Err.Error() }
func (e LineError) Unwrap() error { return e.Err }

var (
	// errNoValue means a line has a name and nothing after it.
	errNoValue = errors.New("no value")
	defaults   = Settings{Host: "localhost", Port: 8080, Timeout: 30 * time.Second}
)

func parse(text string) (settings Settings, err error) {
	settings = defaults
	line := 0
	defer func() {
		if err != nil {
			err = LineError{line, err}
		}
	}()

	for _, raw := range strings.Split(text, "\n") {
		line++
		raw, _, _ = strings.Cut(raw, "#")
		raw = strings.TrimSpace(raw)
		if raw == "" {
			continue
		}
		key, value, found := strings.Cut(raw, "=")
		if !found {
			return settings, errNoValue
		}
		if err := settings.set(strings.TrimSpace(key), strings.TrimSpace(value)); err != nil {
			return settings, err
		}
	}
	return settings, nil
}

func (s *Settings) set(key, value string) (err error) {
	switch strings.ToLower(key) {
	case "host":
		s.Host = value
	case "port":
		s.Port, err = strconv.Atoi(value)
		if err == nil && (s.Port < 1 || s.Port > 65535) {
			err = fmt.Errorf("port %d out of range", s.Port)
		}
	case "debug", "verbose":
		s.Debug, err = strconv.ParseBool(value)
	case "timeout":
		s.Timeout, err = time.ParseDuration(value)
	case "tags":
		for _, tag := range strings.Split(value, ",") {
			s.Tags = append(s.Tags, strings.TrimSpace(tag))
		}
	default:
		err = fmt.Errorf("unknown setting %q", key)
	}
	return err
}

func mustParse(text string) Settings {
	settings, err := parse(text)
	if err != nil {
		panic(err)
	}
	return settings
}

func try(text string) {
	defer func() {
		if r := recover(); r != nil {
			fmt.Println("recovered:", r)
		}
	}()
	fmt.Printf("%+v\n", mustParse(text))
}

func main() {
	try("host = example.com\nport=443 # https\n\ndebug = true\ntags = a, b ,c")
	try("timeout = 1m30s")
	try("port = 70000")
	try("host = x\nport = many")
	try("color = red")

	_, err := parse("host = x\nnonsense")
	var where LineError
	fmt.Println(errors.Is(err, errNoValue), errors.As(err, &where), where.Line)
}
