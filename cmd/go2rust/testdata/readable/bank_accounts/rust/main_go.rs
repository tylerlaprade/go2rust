// Translated from Go by go2rust.

use super::*;
use go_errors as errors;
use go_fmt as fmt;
use gort::{prelude::*, Map, Slice};

/// ErrUnknownAccount is returned when no account has the given owner.
pub static ErrUnknownAccount: Global<error> = Global::new();
pub(crate) fn init_ErrUnknownAccount_() {
    ErrUnknownAccount.store(errors::New("unknown account".into()));
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct InsufficientFundsError {
    pub Owner: GoString,
    pub Balance: i64,
    pub Wanted: i64,
}

pub trait InsufficientFundsErrorMethods {
    fn Error(self) -> GoString;
}

impl InsufficientFundsErrorMethods for Ptr<InsufficientFundsError> {
    fn Error(self) -> GoString {
        fmt::Sprintf(
            "%s has %d cents, not %d".into(),
            args![get!(self.Owner), get!(self.Balance), get!(self.Wanted)],
        )
    }
}

/// Account holds one customer's money, in cents.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Account {
    pub Owner: GoString,
    pub Balance: i64, // never negative
    pub History: Slice<Entry>,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Entry {
    pub Note: GoString,
    pub Amount: i64,
}

pub trait AccountMethods {
    fn Deposit(self, amount: i64, note: GoString);
    fn Withdraw(self, amount: i64, note: GoString) -> error;
}

impl AccountMethods for Ptr<Account> {
    fn Deposit(self, amount: i64, note: GoString) {
        set!(self.Balance += amount);
        set!(
            self.History = get!(self.History).append(&[Entry {
                Note: note,
                Amount: amount,
            }])
        );
    }

    fn Withdraw(self, amount: i64, note: GoString) -> error {
        if amount > get!(self.Balance) {
            return error::of(Ptr::new(InsufficientFundsError {
                Owner: get!(self.Owner),
                Balance: get!(self.Balance),
                Wanted: amount,
            }));
        }
        set!(self.Balance -= amount);
        set!(
            self.History = get!(self.History).append(&[Entry {
                Note: note,
                Amount: -amount,
            }])
        );
        nil()
    }
}

impl Account {
    pub fn Summary(self) -> GoString {
        fmt::Sprintf(
            "%-6s %8.2f in %d entries".into(),
            args![
                self.Owner,
                go_div(self.Balance as f64, 100.0),
                self.History.len()
            ],
        )
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Bank {
    pub accounts: Map<GoString, Ptr<Account>>,
}

pub fn NewBank() -> Ptr<Bank> {
    Ptr::new(Bank {
        accounts: Map::<GoString, Ptr<Account>>::new(),
    })
}

pub trait BankMethods {
    fn Open(self, owner: GoString, opening: i64) -> Ptr<Account>;
    fn Find(self, owner: GoString) -> (Ptr<Account>, error);
    fn Transfer(self, from: GoString, to: GoString, amount: i64) -> error;
}

impl BankMethods for Ptr<Bank> {
    fn Open(self, owner: GoString, opening: i64) -> Ptr<Account> {
        let account = Ptr::new(Account {
            Owner: owner,
            ..Zero::zero()
        });
        account.Deposit(opening, "opening balance".into());
        set!(self.accounts[owner] = account);
        account
    }

    fn Find(self, owner: GoString) -> (Ptr<Account>, error) {
        let (account, ok) = get!(self.accounts).get_ok(&owner);
        if !ok {
            return (
                nil(),
                fmt::Errorf(
                    "find %q: %w".into(),
                    variadic![Iface::new(owner), ErrUnknownAccount.load().to_any()],
                ),
            );
        }
        (account, nil())
    }

    /// Transfer moves amount from one account to another. It changes neither
    /// account when it returns an error.
    fn Transfer(self, from: GoString, to: GoString, amount: i64) -> error {
        let (source, mut err) = self.Find(from);
        if err != nil() {
            return err;
        }
        let (v1, v2) = self.Find(to);
        let target = v1;
        err = v2;
        if err != nil() {
            return err;
        }
        // Withdraw first: it is the step that can still fail.
        {
            let err = source.Withdraw(amount, "to " + to);
            if err != nil() {
                return fmt::Errorf(
                    "transfer to %s: %w".into(),
                    variadic![Iface::new(to), err.to_any()],
                );
            }
        }
        target.Deposit(amount, "from " + from);
        nil()
    }
}

pub fn main_go() {
    let bank = NewBank();
    let ada = bank.Open("Ada".into(), 12500);
    bank.Open("Grace".into(), 300);
    let transfers: Slice<Struct_from_to_amount_b5d815_<GoString, GoString, i64>> =
        Slice::from(vec![
            Struct_from_to_amount_b5d815_::<GoString, GoString, i64> {
                from: "Ada".into(),
                to: "Grace".into(),
                amount: 2550,
            },
            Struct_from_to_amount_b5d815_::<GoString, GoString, i64> {
                from: "Grace".into(),
                to: "Ada".into(),
                amount: 9999,
            },
            Struct_from_to_amount_b5d815_::<GoString, GoString, i64> {
                from: "Ada".into(),
                to: "Linus".into(),
                amount: 100,
            },
        ]);
    for (i, t) in transfers.range() {
        let err = bank.Transfer(t.from, t.to, t.amount);
        let short: Ptr<Ptr<InsufficientFundsError>> = Ptr::new_zero();
        if err == nil() {
            fmt::Printf("%d: moved %d\n".into(), args![i, t.amount]);
        } else if errors::As(err, Iface::new(short)) {
            fmt::Printf(
                "%d: %v (short by %d)\n".into(),
                variadic![
                    Iface::new(i),
                    err.to_any(),
                    Iface::new(get!(short.Wanted) - get!(short.Balance))
                ],
            );
        } else if errors::Is(err, ErrUnknownAccount.load()) {
            fmt::Printf("%d: %v\n".into(), variadic![Iface::new(i), err.to_any()]);
        }
    }

    // A copy of the struct does not see later deposits.
    let snapshot = ada.load();
    ada.Deposit(1, "interest".into());
    fmt::Println(args![snapshot.Summary()]);
    fmt::Println(args![ada.load().Summary()]);
    for (_, entry) in get!(ada.History).range() {
        fmt::Printf("  %+d %s\n".into(), args![entry.Amount, entry.Note]);
    }
}
