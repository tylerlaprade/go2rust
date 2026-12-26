#define _GNU_SOURCE
#include <dlfcn.h>
#include <linux/futex.h>
#include <pthread.h>
#include <stdatomic.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>

static _Thread_local int wakes_slowly __attribute__((tls_model("initial-exec")));
static _Atomic long slowed;
static int (*unlock)(pthread_mutex_t *);

void wake_slowly(void) { wakes_slowly = 1; }
long wakes_slowed(void) { return slowed; }

__attribute__((constructor)) static void find(void) { unlock = dlsym(RTLD_NEXT, "pthread_mutex_unlock"); }

static long now(void) {
  struct timespec t;
  clock_gettime(CLOCK_MONOTONIC, &t);
  return t.tv_sec * 1000000000L + t.tv_nsec;
}

int pthread_mutex_unlock(pthread_mutex_t *m) {
  int kind = m->__data.__kind & 127;
  if (!wakes_slowly || (kind != PTHREAD_MUTEX_TIMED_NP && kind != PTHREAD_MUTEX_ADAPTIVE_NP)) return unlock(m);
  m->__data.__owner = 0;
  m->__data.__nusers--;
  if (atomic_exchange((_Atomic int *)&m->__data.__lock, 0) > 1) {
    slowed++;
    for (long end = now() + 200000; now() < end;) {}
    syscall(SYS_futex, &m->__data.__lock, FUTEX_WAKE | FUTEX_PRIVATE_FLAG, 1);
  }
  return 0;
}
