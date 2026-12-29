// Translated from Go by go2rust.

use super::*;
use gort::{prelude::*, Map, Slice};

go_metadata! {
    struct InsufficientFundsError("main.InsufficientFundsError", "main", 32, comparable) {
        exported Owner: GoString,
        exported Balance: i64,
        exported Wanted: i64,
    }
    pointer Error() -> GoString = "Error() string";
}

go_metadata! {
    struct Account("main.Account", "main", 48, plain) {
        exported Owner: GoString,
        exported Balance: i64,
        exported History: Slice<Entry>,
    }
    pointer Deposit(a0_: i64, a1_: GoString) -> () = "Deposit(int64, string)";
    value Summary() -> GoString = "Summary() string";
    pointer Withdraw(a0_: i64, a1_: GoString) -> error = "Withdraw(int64, string) error";
}

go_metadata! {
    struct Entry("main.Entry", "main", 24, comparable) {
        exported Note: GoString,
        exported Amount: i64,
    }
}

go_metadata! {
    struct Bank("main.Bank", "main", 8, plain) {
        private accounts: Map<GoString, Ptr<Account>>,
    }
    pointer Find(a0_: GoString) -> (Ptr<Account>, error) = "Find(string) (*main.Account, error)";
    pointer Open(a0_: GoString, a1_: i64) -> Ptr<Account> = "Open(string, int64) *main.Account";
    pointer Transfer(a0_: GoString, a1_: GoString, a2_: i64) -> error = "Transfer(string, string, int64) error";
}
