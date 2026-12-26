package main

import (
	"errors"
	"fmt"
	"io/fs"
	"regexp"
	"time"

	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/mock"
	"github.com/stretchr/testify/require"
)

var address = regexp.MustCompile(`(?m) \+0x[0-9a-f]+$|\([^()\n]*0x[^()\n]*\)$|\(\.\.\.\)$|0x[0-9a-f]{6,}`)

var trace = regexp.MustCompile(`(?s)Error Trace:.*?\n\s*Error: `)

type recorder struct{}

func (recorder) Errorf(format string, args ...any) {
	fmt.Println(address.ReplaceAllString(trace.ReplaceAllString(fmt.Sprintf(format, args...), "Error: "), ""))
}

func (recorder) Logf(format string, args ...any) {
	fmt.Printf("log: %.40s\n", fmt.Sprintf(format, args...))
}

func (recorder) FailNow() { panic("stopped") }

type point struct {
	X, Y int
	Name string
}

type store struct{ mock.Mock }

func (s *store) Get(key string) (int, error) {
	args := s.Called(key)
	return args.Int(0), args.Error(1)
}

func main() {
	t := recorder{}
	fmt.Println(assert.Equal(t, 1, 1), assert.Equal(t, point{1, 2, "a"}, point{1, 3, "a"}, "points of %s", "a"))
	fmt.Println(assert.Equal(t, "one\ntwo\n", "one\nthree\n"), assert.Equal(t, int32(1), int64(1)), assert.EqualValues(t, int32(1), int64(1)))
	fmt.Println(assert.ElementsMatch(t, []int{1, 2, 2}, []int{2, 1, 3}), assert.Subset(t, []int{1, 2, 3}, []int{1, 3}), assert.Len(t, "abc", 2))
	fmt.Println(assert.ErrorIs(t, fmt.Errorf("open: %w", fs.ErrNotExist), fs.ErrNotExist), assert.ErrorContains(t, errors.New("disk full"), "empty"), assert.NoError(t, errors.New("bad")))
	var target *fs.PathError
	fmt.Println(assert.ErrorAs(t, errors.New("plain"), &target), assert.Nil(t, target), assert.NotNil(t, nil))
	fmt.Println(assert.Panics(t, func() { panic("x") }), assert.PanicsWithValue(t, "y", func() { panic("x") }), assert.NotPanics(t, func() {}))
	fmt.Println(assert.InDelta(t, 1.0, 1.05, 0.1), assert.InEpsilon(t, 100, 120, 0.1), assert.JSONEq(t, `{"a":1,"b":[2]}`, `{"b":[2],"a":1}`), assert.JSONEq(t, `{"a":1}`, `{"a":2}`))
	fmt.Println(assert.Contains(t, map[string]int{"a": 1}, "b"), assert.Regexp(t, "^a+$", "aab"), assert.Greater(t, 1, 2), assert.WithinDuration(t, time.Unix(0, 0), time.Unix(9, 0), time.Second))
	fmt.Println(assert.ObjectsAreEqual([]byte(nil), []byte{}), assert.Empty(t, map[int]int{}), assert.Zero(t, point{}), assert.IsType(t, 1, "a"), assert.Implements(t, (*error)(nil), errors.New("e")))
	fmt.Println(assert.Eventually(t, func() bool { return true }, time.Second, time.Millisecond))

	s := &store{}
	s.On("Get", "a").Return(1, nil).Once()
	s.On("Get", mock.MatchedBy(func(k string) bool { return len(k) > 3 })).Return(0, errors.New("long"))
	fmt.Println(s.Get("a"))
	fmt.Println(s.Get("long"))
	fmt.Println(s.AssertNumberOfCalls(t, "Get", 2), s.AssertExpectations(t), s.AssertNotCalled(t, "Get", "b"))
	defer func() { fmt.Println("recovered", recover()) }()
	require.True(t, false, "required")
	fmt.Println("not reached")
}
