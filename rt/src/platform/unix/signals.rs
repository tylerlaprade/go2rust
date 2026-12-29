use crate::native::os_signal::{Signals, IGNORED};
use crate::platform::Disposition;

static HANDLED: Signals = Signals::none();
static IGNORED_BEFORE_IT_WAS_WANTED: Signals = Signals::none();

pub(crate) enum Unasked {
    Ends,
    Crashes,
    Panics,
    GoesOn,
    IsProfiling,
    StopsOrContinues,
    IsTheSystems,
}

pub(crate) fn unasked(sig: i32) -> Unasked {
    match sig {
        libc::SIGHUP | libc::SIGINT | libc::SIGTERM => Unasked::Ends,
        libc::SIGQUIT | libc::SIGABRT | libc::SIGILL | libc::SIGTRAP | libc::SIGSYS | crate::platform::ANOTHER_SIGNAL_THAT_CRASHES => Unasked::Crashes,
        libc::SIGFPE | libc::SIGSEGV | libc::SIGBUS => Unasked::Panics,
        libc::SIGPROF => Unasked::IsProfiling,
        libc::SIGCONT | libc::SIGTSTP | libc::SIGTTIN | libc::SIGTTOU => Unasked::StopsOrContinues,
        libc::SIGKILL | libc::SIGSTOP => Unasked::IsTheSystems,
        _ if crate::platform::SIGNALS_OF_THE_C_LIBRARY.contains(&sig) => Unasked::IsTheSystems,
        1..=crate::platform::LAST_SIGNAL => Unasked::GoesOn,
        _ => Unasked::IsTheSystems,
    }
}

fn os_signal_changes(sig: i32) -> bool {
    match unasked(sig) {
        Unasked::Ends | Unasked::GoesOn | Unasked::StopsOrContinues => !crate::platform::stops_threads(sig),
        Unasked::Crashes => matches!(sig, libc::SIGQUIT | libc::SIGABRT),
        Unasked::Panics | Unasked::IsProfiling | Unasked::IsTheSystems => false,
    }
}

fn is_ignored_by_the_process(sig: i32) -> bool {
    let mut now = std::mem::MaybeUninit::<libc::sigaction>::uninit();
    unsafe { libc::sigaction(sig, std::ptr::null(), now.as_mut_ptr()) == 0 && now.assume_init().sa_sigaction == libc::SIG_IGN }
}

fn may_stay_ignored(sig: i32) -> bool {
    matches!(sig, libc::SIGHUP | libc::SIGINT)
}

#[cfg(target_os = "linux")]
pub(crate) fn remember_if_ignored(sig: i32) {
    if is_ignored_by_the_process(sig) {
        IGNORED_BEFORE_IT_WAS_WANTED.add(sig);
    }
}

pub(crate) fn sigpipe_was_ignored() -> bool {
    IGNORED_BEFORE_IT_WAS_WANTED.has(libc::SIGPIPE)
}

pub(crate) fn start() {
    for sig in 1..=crate::platform::LAST_SIGNAL {
        match unasked(sig) {
            Unasked::StopsOrContinues | Unasked::IsTheSystems | Unasked::Panics => {}
            Unasked::Ends | Unasked::Crashes | Unasked::GoesOn | Unasked::IsProfiling => {
                if may_stay_ignored(sig) && is_ignored_by_the_process(sig) {
                    IGNORED_BEFORE_IT_WAS_WANTED.add(sig);
                    IGNORED.add(sig);
                } else if !crate::platform::stops_threads(sig) {
                    HANDLED.add(sig);
                    crate::platform::handle(sig);
                }
            }
        }
    }
}

pub(crate) fn reset_in_a_child() {
    for sig in 1..=crate::platform::LAST_SIGNAL {
        if HANDLED.has(sig) {
            unsafe { libc::signal(sig, libc::SIG_DFL) };
        } else if crate::platform::stops_threads(sig) {
            unsafe { libc::signal(sig, if IGNORED.has(sig) { libc::SIG_IGN } else { libc::SIG_DFL }) };
        }
    }
}

pub(crate) fn set_signal(sig: i32, action: Disposition) {
    match action {
        Disposition::Catch => {
            if os_signal_changes(sig) && HANDLED.add(sig) {
                if is_ignored_by_the_process(sig) {
                    IGNORED_BEFORE_IT_WAS_WANTED.add(sig);
                } else {
                    IGNORED_BEFORE_IT_WAS_WANTED.remove(sig);
                }
                crate::platform::handle(sig);
            }
        }
        Disposition::Default => {
            if may_stay_ignored(sig) && IGNORED_BEFORE_IT_WAS_WANTED.has(sig) {
                HANDLED.remove(sig);
                unsafe { libc::signal(sig, libc::SIG_IGN) };
            }
        }
        Disposition::Ignore => {
            if os_signal_changes(sig) {
                HANDLED.remove(sig);
                unsafe { libc::signal(sig, libc::SIG_IGN) };
            }
        }
    }
}
