// A program of the everyday kind: command-line flags with their defaults,
// lines read with bufio.Reader and parsed with fmt.Sscanf, running
// statistics with math, and fmt's numeric verbs.
package main

import (
	"bufio"
	"flag"
	"fmt"
	"io"
	"math"
	"os"
	"strings"
)

type Stats struct {
	n              int
	sum, sumSq     float64
	min, max       float64
}

func (s *Stats) Add(x float64) {
	if s.n == 0 || x < s.min {
		s.min = x
	}
	if s.n == 0 || x > s.max {
		s.max = x
	}
	s.n++
	s.sum += x
	s.sumSq += x * x
}

func (s Stats) Mean() float64 { return s.sum / float64(s.n) }
func (s Stats) Std() float64 {
	m := s.Mean()
	return math.Sqrt(s.sumSq/float64(s.n) - m*m)
}

func main() {
	verbose := flag.Bool("v", false, "verbose")
	prec := flag.Int("p", 2, "precision")
	flag.Parse()
	fmt.Println(*verbose, *prec, flag.NArg(), len(os.Args) > 0)

	r := bufio.NewReader(os.Stdin)
	var st Stats
	bad := 0
	for {
		line, err := r.ReadString('\n')
		line = strings.TrimSpace(line)
		if line != "" {
			var name string
			var v float64
			if n, serr := fmt.Sscanf(line, "%s %f", &name, &v); serr == nil && n == 2 {
				st.Add(v)
			} else {
				bad++
			}
		}
		if err == io.EOF {
			break
		}
		if err != nil {
			fmt.Println("err", err)
			break
		}
	}
	fmt.Printf("n=%d bad=%d mean=%.*f std=%.3f min=%g max=%g\n", st.n, bad, *prec, st.Mean(), st.Std(), st.min, st.max)
	fmt.Println(math.Inf(1), -math.Inf(1), math.NaN(), math.MaxInt64, math.Pi)
	fmt.Printf("%e %E %g %.3g %08.3f %+d %x %o %b %c %q\n", 123456.789, 0.000123, 1e21, 3.14159, -3.14159, 5, 255, 8, 5, 'G', "hi")
	fmt.Printf("%5.1f|%-8.2f|%t|%v|\n", 2.25, 1.0/3, true, []float64{1, 2.5})
	fmt.Println(math.Floor(-2.5), math.Ceil(2.1), math.Round(2.5), math.Trunc(-2.7), math.Abs(-3), math.Pow(2, 10), math.Mod(7, 3), math.Hypot(3, 4))
	fmt.Println(int(math.Sqrt(50)), 7/2, -7/2, 7%3, -7%3, 1<<10, float32(0.1), 0.1+0.2)
	var x, y int
	n, err := fmt.Sscan("10 20", &x, &y)
	fmt.Println(n, err, x+y)
}
