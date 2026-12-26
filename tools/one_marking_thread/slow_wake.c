#include <pthread.h>
#include <stdint.h>
#include <time.h>

extern uint32_t __psynch_mutexdrop(pthread_mutex_t *, uint32_t, uint32_t, uint64_t, uint32_t);

static _Thread_local int wakes_slowly;
static _Atomic long slowed;

void wake_slowly(void) { wakes_slowly = 1; }
long wakes_slowed(void) { return slowed; }

static uint32_t slow_wake(pthread_mutex_t *mutex, uint32_t locks, uint32_t unlocks, uint64_t owner, uint32_t flags) {
  if (wakes_slowly) {
    slowed++;
    uint64_t end = clock_gettime_nsec_np(CLOCK_UPTIME_RAW) + 200000;
    while (clock_gettime_nsec_np(CLOCK_UPTIME_RAW) < end) {}
  }
  return __psynch_mutexdrop(mutex, locks, unlocks, owner, flags);
}

__attribute__((used, section("__DATA,__interpose"))) static const struct {
  const void *with, *of;
} interposed = {slow_wake, __psynch_mutexdrop};
