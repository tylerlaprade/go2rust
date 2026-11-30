// Package b hands out c's types, which main does not import.
package b

import "example.com/takennames/c"

func Get() c.Duration { return 7 }

func Name() c.Duration_ { return c.Label() }

func Count() int { return c.Count() }
