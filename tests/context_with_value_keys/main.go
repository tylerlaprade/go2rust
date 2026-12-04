package main

import (
	"context"
	"fmt"
	"time"
)

// Request-scoped values carried through a context, keyed the ways Go code
// keys them: an empty struct, a defined string, a struct with fields, and a
// pointer to a package-level key.

type requestIDKey struct{}

type headerKey string

type scopedKey struct {
	scope string
	id    int
}

type contextKey struct{ name string }

var userKey = &contextKey{"user"}

type user struct {
	Name  string
	Admin bool
}

func requestID(ctx context.Context) string {
	if id, ok := ctx.Value(requestIDKey{}).(string); ok {
		return id
	}
	return "none"
}

func currentUser(ctx context.Context) (user, bool) {
	u, ok := ctx.Value(userKey).(user)
	return u, ok
}

func handle(ctx context.Context, path string) {
	u, ok := currentUser(ctx)
	fmt.Printf("%s request=%s user=%v/%t lang=%v\n", path, requestID(ctx), u, ok, ctx.Value(headerKey("Accept-Language")))
}

func main() {
	ctx := context.Background()
	handle(ctx, "/health")

	ctx = context.WithValue(ctx, requestIDKey{}, "req-42")
	ctx = context.WithValue(ctx, userKey, user{Name: "ada", Admin: true})
	ctx = context.WithValue(ctx, headerKey("Accept-Language"), "en-GB")
	handle(ctx, "/admin")

	// A key of another type with the same text is a different key.
	fmt.Println(ctx.Value("Accept-Language") == nil, ctx.Value(headerKey("Accept-Language")))

	// A later value with an equal key shadows the earlier one.
	ctx = context.WithValue(ctx, scopedKey{"tenant", 1}, "north")
	inner := context.WithValue(ctx, scopedKey{"tenant", 1}, "south")
	fmt.Println(ctx.Value(scopedKey{"tenant", 1}), inner.Value(scopedKey{"tenant", 1}), inner.Value(scopedKey{"tenant", 2}))

	// Another pointer with the same contents is a different key.
	fmt.Println(ctx.Value(&contextKey{"user"}) == nil)

	// Values pass through a cancelable child.
	child, cancel := context.WithTimeout(inner, time.Hour)
	defer cancel()
	handle(child, "/child")
	cancel()
	fmt.Println(child.Err(), requestID(child))

	fmt.Println(context.WithValue(context.Background(), requestIDKey{}, "req-7"))
	fmt.Println(context.WithValue(context.TODO(), headerKey("X-Trace"), 99))
}
