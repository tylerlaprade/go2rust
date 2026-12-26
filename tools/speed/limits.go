package main

const stopgapTimesTheSizeOfGo = 12.5

var mostTimesAsLongAsGo = map[string]float64{
	"array behind a pointer":             1.5,
	"local array":                        1.5,
	"shift by a signed count":            0.7,
	"shift by an unsigned count":         0.7,
	"division by a constant":             1.7,
	"remainder by a constant":            1.7,
	"remainder by a variable":            1.2,
	"strings.Builder":                    2.2,
	"values in an interface":             1.5,
	"method in another package":          1.25,
	"grid in another package":            1.1,
	"nested calls in another package":    2,
	"deferred call":                      3.4,
	"recovered panic":                    1,
	"recovered panic beneath many calls": 0.2,
}
