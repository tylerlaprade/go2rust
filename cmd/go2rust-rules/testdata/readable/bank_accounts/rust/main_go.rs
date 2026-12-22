// Translated from Go by go2rust.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    unused_mut,
    unused_variables,
    unused_parens,
    unreachable_code,
    arithmetic_overflow,
    unconditional_panic,
    dead_code,
    unused_imports,
    clippy::all
)]

use super::*;
use go_errors as errors;
use go_fmt as fmt;
use gort::prelude::*;

/// ErrUnknownAccount is returned when no account has the given owner.
pub fn ErrUnknownAccount() -> Ptr<error> {
    static V: std::sync::OnceLock<Ptr<error>> = std::sync::OnceLock::new();
    *V.get_or_init(|| Ptr::<error>::new_zero())
}
pub(crate) fn init_ErrUnknownAccount() {
    ErrUnknownAccount().store(errors::New(GoString::lit("unknown account")));
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct InsufficientFundsError {
    pub Owner: GoString,
    pub Balance: i64,
    pub Wanted: i64,
}

impl InsufficientFundsError {
    pub fn Error(mut e: Ptr<InsufficientFundsError>) -> GoString {
        return {
            let a1 = Iface::new(e.with(|v_| v_.Owner));
            let a2 = Iface::new(e.with(|v_| v_.Balance));
            let a3 = Iface::new(e.with(|v_| v_.Wanted));
            fmt::Sprintf(
                GoString::lit("%s has %d cents, not %d"),
                Variadic(Slice::from(vec![a1, a2, a3])),
            )
        };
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

impl Account {
    pub fn Deposit(mut a: Ptr<Account>, mut amount: i64, mut note: GoString) {
        {
            let value = (a.with(|v_| v_.Balance) + amount);
            a.with_mut(|v_| v_.Balance = value);
        }
        {
            let value = {
                let t1 = a.with(|v_| v_.History);
                let a2 = Entry {
                    Note: note,
                    Amount: amount,
                };
                t1.append(&[a2])
            };
            a.with_mut(|v_| v_.History = value)
        };
    }
}

impl Account {
    pub fn Withdraw(mut a: Ptr<Account>, mut amount: i64, mut note: GoString) -> error {
        if amount > a.with(|v_| v_.Balance) {
            return Iface::new(Ptr::new(InsufficientFundsError {
                Owner: a.with(|v_| v_.Owner),
                Balance: a.with(|v_| v_.Balance),
                Wanted: amount,
            }))
            .to::<error>();
        }
        {
            let value = (a.with(|v_| v_.Balance) - amount);
            a.with_mut(|v_| v_.Balance = value);
        }
        {
            let value = {
                let t1 = a.with(|v_| v_.History);
                let a2 = Entry {
                    Note: note,
                    Amount: (-amount),
                };
                t1.append(&[a2])
            };
            a.with_mut(|v_| v_.History = value)
        };
        return <error as Zero>::zero();
    }
}

impl Account {
    pub fn Summary(mut self) -> GoString {
        return {
            let a1 = Iface::new(self.Owner);
            let a2 = Iface::new(go_div((self.Balance as f64), 100.0f64));
            let a3 = Iface::new(self.History.len());
            fmt::Sprintf(
                GoString::lit("%-6s %8.2f in %d entries"),
                Variadic(Slice::from(vec![a1, a2, a3])),
            )
        };
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Bank {
    pub accounts: Map<GoString, Ptr<Account>>,
}

pub fn NewBank() -> Ptr<Bank> {
    return Ptr::new(Bank {
        accounts: Map::<GoString, Ptr<Account>>::new(),
    });
}

impl Bank {
    pub fn Open(mut b: Ptr<Bank>, mut owner: GoString, mut opening: i64) -> Ptr<Account> {
        let mut account: Ptr<Account> = Ptr::new(Account {
            Owner: owner,
            ..Zero::zero()
        });
        Account::Deposit(account, opening, GoString::lit("opening balance"));
        {
            let t1 = b.with(|v_| v_.accounts);
            t1.insert(owner, account)
        };
        return account;
    }
}

impl Bank {
    pub fn Find(mut b: Ptr<Bank>, mut owner: GoString) -> (Ptr<Account>, error) {
        let (mut account, mut ok): (Ptr<Account>, bool) = b.with(|v_| v_.accounts).get_ok(&owner);
        if !ok {
            return (
                <Ptr<Account> as Zero>::zero(),
                fmt::Errorf(
                    GoString::lit("find %q: %w"),
                    Variadic(Slice::from(vec![
                        Iface::new(owner),
                        ErrUnknownAccount().load().to_any(),
                    ])),
                ),
            );
        }
        return (account, <error as Zero>::zero());
    }
}

impl Bank {
    /// Transfer moves amount from one account to another. It changes neither
    /// account when it returns an error.
    pub fn Transfer(
        mut b: Ptr<Bank>,
        mut from: GoString,
        mut to: GoString,
        mut amount: i64,
    ) -> error {
        let (mut source, mut err): (Ptr<Account>, error) = Bank::Find(b, from);
        if !err.is_nil() {
            return err;
        }
        let (v1, v2) = Bank::Find(b, to);
        let mut target: Ptr<Account> = v1;
        err = v2;
        if !err.is_nil() {
            return err;
        }
        // Withdraw first: it is the step that can still fail.
        {
            let mut err: error = Account::Withdraw(source, amount, (GoString::lit("to ") + to));
            if !err.is_nil() {
                return fmt::Errorf(
                    GoString::lit("transfer to %s: %w"),
                    Variadic(Slice::from(vec![Iface::new(to), err.to_any()])),
                );
            }
        }
        Account::Deposit(target, amount, (GoString::lit("from ") + from));
        return <error as Zero>::zero();
    }
}

pub fn main_go() {
    let mut bank: Ptr<Bank> = NewBank();
    let mut ada: Ptr<Account> = Bank::Open(bank, GoString::lit("Ada"), 12500i64);
    Bank::Open(bank, GoString::lit("Grace"), 300i64);
    let mut transfers: Slice<Struct_from_to_amount_4f30b3<GoString, GoString, i64>> =
        Slice::from(vec![
            Struct_from_to_amount_4f30b3::<GoString, GoString, i64> {
                from: GoString::lit("Ada"),
                to: GoString::lit("Grace"),
                amount: 2550i64,
            },
            Struct_from_to_amount_4f30b3::<GoString, GoString, i64> {
                from: GoString::lit("Grace"),
                to: GoString::lit("Ada"),
                amount: 9999i64,
            },
            Struct_from_to_amount_4f30b3::<GoString, GoString, i64> {
                from: GoString::lit("Ada"),
                to: GoString::lit("Linus"),
                amount: 100i64,
            },
        ]);
    for (k1, v2) in transfers.range() {
        let mut i: isize = k1;
        let mut t: Struct_from_to_amount_4f30b3<GoString, GoString, i64> = v2;
        let mut err: error = Bank::Transfer(bank, t.from, t.to, t.amount);
        let short: Ptr<Ptr<InsufficientFundsError>> = Ptr::new_zero();
        {
            if err.is_nil() {
                fmt::Printf(
                    GoString::lit("%d: moved %d\n"),
                    Variadic(Slice::from(vec![Iface::new(i), Iface::new(t.amount)])),
                );
            } else if errors::As(err, Iface::new(short)) {
                fmt::Printf(
                    GoString::lit("%d: %v (short by %d)\n"),
                    Variadic(Slice::from(vec![
                        Iface::new(i),
                        err.to_any(),
                        Iface::new(
                            ({
                                let t3 = short.load();
                                t3.with(|v_| v_.Wanted)
                            } - {
                                let t4 = short.load();
                                t4.with(|v_| v_.Balance)
                            }),
                        ),
                    ])),
                );
            } else if errors::Is(err, ErrUnknownAccount().load()) {
                fmt::Printf(
                    GoString::lit("%d: %v\n"),
                    Variadic(Slice::from(vec![Iface::new(i), err.to_any()])),
                );
            }
        }
    }

    // A copy of the struct does not see later deposits.
    let mut snapshot: Account = ada.load();
    Account::Deposit(ada, 1i64, GoString::lit("interest"));
    fmt::Println(Variadic(Slice::from(vec![Iface::new(Account::Summary(
        snapshot,
    ))])));
    fmt::Println(Variadic(Slice::from(vec![Iface::new(Account::Summary(
        ada.load(),
    ))])));
    for (k5, v6) in ada.with(|v_| v_.History).range() {
        let mut entry: Entry = v6;
        {
            let a7 = Iface::new(entry.Amount);
            let a8 = Iface::new(entry.Note);
            fmt::Printf(
                GoString::lit("  %+d %s\n"),
                Variadic(Slice::from(vec![a7, a8])),
            )
        };
    }
}

go_struct!(InsufficientFundsError { Owner, Balance, Wanted } compare { Owner: GoString, Balance: i64, Wanted: i64 });
impl GoType for InsufficientFundsError {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.InsufficientFundsError",
            "main",
            gort::Kind::Struct,
            32,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<GoString>(
                        "Owner",
                        std::mem::offset_of!(Self, Owner),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<i64>(
                        "Balance",
                        std::mem::offset_of!(Self, Balance),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<i64>(
                        "Wanted",
                        std::mem::offset_of!(Self, Wanted),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![gort::Method::of::<Ptr<Self>, _>(
            "Error() string",
            __InsufficientFundsError_ptr_Error as fn(&gort::Val) -> GoString,
        )]
    }
}
fn __InsufficientFundsError_ptr_Error(r: &gort::Val) -> GoString {
    InsufficientFundsError::Error(*r.downcast_ref::<Ptr<InsufficientFundsError>>().unwrap())
}

go_struct!(Account {
    Owner,
    Balance,
    History
});
impl GoType for Account {
    fn go_type() -> &'static gort::Type {
        gort::describe::<Self>(
            "main.Account",
            "main",
            gort::Kind::Struct,
            48,
            || {
                vec![gort::Method::of::<Self, _>(
                    "Summary() string",
                    __Account_Summary as fn(&gort::Val) -> GoString,
                )]
            },
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<GoString>(
                        "Owner",
                        std::mem::offset_of!(Self, Owner),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<i64>(
                        "Balance",
                        std::mem::offset_of!(Self, Balance),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<Slice<Entry>>(
                        "History",
                        std::mem::offset_of!(Self, History),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![
            gort::Method::of::<Ptr<Self>, _>(
                "Deposit(int64, string)",
                __Account_ptr_Deposit as fn(&gort::Val, i64, GoString) -> (),
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Summary() string",
                __Account_ptr_Summary as fn(&gort::Val) -> GoString,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Withdraw(int64, string) error",
                __Account_ptr_Withdraw as fn(&gort::Val, i64, GoString) -> error,
            ),
        ]
    }
}
fn __Account_Summary(r: &gort::Val) -> GoString {
    Account::Summary(*r.downcast_ref::<Account>().unwrap())
}
fn __Account_ptr_Deposit(r: &gort::Val, a0: i64, a1: GoString) -> () {
    Account::Deposit(*r.downcast_ref::<Ptr<Account>>().unwrap(), a0, a1)
}
fn __Account_ptr_Summary(r: &gort::Val) -> GoString {
    Account::Summary(
        (*r.downcast_ref::<Ptr<Account>>().unwrap())
            .load_receiver("main.Account.Summary", "Account"),
    )
}
fn __Account_ptr_Withdraw(r: &gort::Val, a0: i64, a1: GoString) -> error {
    Account::Withdraw(*r.downcast_ref::<Ptr<Account>>().unwrap(), a0, a1)
}

go_struct!(Entry { Note, Amount } compare { Note: GoString, Amount: i64 });
impl GoType for Entry {
    fn go_type() -> &'static gort::Type {
        gort::describe_comparable::<Self>(
            "main.Entry",
            "main",
            gort::Kind::Struct,
            24,
            || vec![],
            gort::Parts::Struct(|| {
                vec![
                    gort::Field::new::<GoString>(
                        "Note",
                        std::mem::offset_of!(Self, Note),
                        true,
                        false,
                        "",
                    ),
                    gort::Field::new::<i64>(
                        "Amount",
                        std::mem::offset_of!(Self, Amount),
                        true,
                        false,
                        "",
                    ),
                ]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![]
    }
}

go_struct!(Bank { accounts });
impl GoType for Bank {
    fn go_type() -> &'static gort::Type {
        gort::describe::<Self>(
            "main.Bank",
            "main",
            gort::Kind::Struct,
            8,
            || vec![],
            gort::Parts::Struct(|| {
                vec![gort::Field::new::<Map<GoString, Ptr<Account>>>(
                    "accounts",
                    std::mem::offset_of!(Self, accounts),
                    false,
                    false,
                    "",
                )]
            }),
        )
    }
    fn ptr_methods() -> Vec<gort::Method> {
        vec![
            gort::Method::of::<Ptr<Self>, _>(
                "Find(string) (*main.Account, error)",
                __Bank_ptr_Find as fn(&gort::Val, GoString) -> (Ptr<Account>, error),
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Open(string, int64) *main.Account",
                __Bank_ptr_Open as fn(&gort::Val, GoString, i64) -> Ptr<Account>,
            ),
            gort::Method::of::<Ptr<Self>, _>(
                "Transfer(string, string, int64) error",
                __Bank_ptr_Transfer as fn(&gort::Val, GoString, GoString, i64) -> error,
            ),
        ]
    }
}
fn __Bank_ptr_Find(r: &gort::Val, a0: GoString) -> (Ptr<Account>, error) {
    Bank::Find(*r.downcast_ref::<Ptr<Bank>>().unwrap(), a0)
}
fn __Bank_ptr_Open(r: &gort::Val, a0: GoString, a1: i64) -> Ptr<Account> {
    Bank::Open(*r.downcast_ref::<Ptr<Bank>>().unwrap(), a0, a1)
}
fn __Bank_ptr_Transfer(r: &gort::Val, a0: GoString, a1: GoString, a2: i64) -> error {
    Bank::Transfer(*r.downcast_ref::<Ptr<Bank>>().unwrap(), a0, a1, a2)
}
