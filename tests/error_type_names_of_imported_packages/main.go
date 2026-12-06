// %T of an error held in an error variable names the error's own type for
// the exported error types of the translated packages the program imports,
// as it does for the program's own.
package main

import (
	"encoding/csv"
	"errors"
	"fmt"
	"net/url"
	"strconv"
	"strings"
	"time"
)

type configError struct{ key string }

func (e configError) Error() string { return "bad key " + e.key }

func main() {
	var errs []error
	_, err := strconv.Atoi("12x")
	errs = append(errs, err)
	_, err = strconv.ParseFloat("1e999", 64)
	errs = append(errs, err)
	_, err = time.Parse("2006-01-02", "2024-13-01")
	errs = append(errs, err)
	_, err = url.Parse("http://[::1")
	errs = append(errs, err)
	_, err = csv.NewReader(strings.NewReader("a,\"b\n")).ReadAll()
	errs = append(errs, err)
	errs = append(errs, configError{"port"})
	errs = append(errs, fmt.Errorf("loading: %w", errs[0]))
	errs = append(errs, errors.New("plain"))
	errs = append(errs, nil)
	for _, e := range errs {
		fmt.Printf("%T\n", e)
	}
	var numErr *strconv.NumError
	fmt.Println(errors.As(errs[6], &numErr), numErr.Func, numErr.Num)
}
