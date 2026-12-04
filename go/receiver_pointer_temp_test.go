package main

import (
	"strings"
	"testing"
)

// A method called on a pointer read out of a map runs with the struct's
// cell free, as one called on a pointer variable does (#638).
func TestPointerReceiverFromMapIndexReleasesCell(t *testing.T) {
	rust := transpileTypedRegression(t, `package main

import "fmt"

type Account struct{ Balance int }

func (a *Account) Get() int { return a.Balance }

func (a *Account) Add(n int) { a.Balance += n }

func main() {
	accounts := map[int]*Account{1: {Balance: 5}}
	accounts[1].Add(2)
	fmt.Println(accounts[1].Get())
}
`)
	for _, want := range []string{
		"let __recv_ptr: *mut Account = { let mut __recv_guard = __recv.borrow_mut(); __recv_guard.as_mut().unwrap() as *mut Account }; let __result = unsafe { &mut *__recv_ptr }.add(",
		"let __recv_ptr: *const Account = { let __recv_guard = __recv.borrow(); __recv_guard.as_ref().unwrap() as *const Account }; let __result = unsafe { &*__recv_ptr }.get()",
	} {
		if !strings.Contains(rust, want) {
			t.Fatalf("expected %q in:\n%s", want, rust)
		}
	}
}
