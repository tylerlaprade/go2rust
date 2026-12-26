#define GC_THREADS
#define GC_NO_THREAD_REDIRECTS
#include <gc.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

enum { FINISHED = 0, HUNG = 3, NOT_SLOWED = 4, ALLOCATING_THREADS = 6, SECONDS_WITHOUT_A_COLLECTION = 5 };

void wake_slowly(void);
long wakes_slowed(void);
static int seconds;

struct cell {
  struct cell *next;
  long fill[3];
};

static void *allocate(void *unused) {
  struct cell *kept = 0;
  wake_slowly();
  for (long i = 0;; i++) {
    struct cell *made = GC_MALLOC(sizeof *made);
    made->next = i % 500 ? kept : 0;
    kept = made;
  }
  return unused;
}

static void *collect(void *unused) {
  for (;;) GC_gcollect();
  return unused;
}

static void *watch(void *unused) {
  long collections = -1;
  int still = 0;
  for (int i = 0; i < seconds && still < SECONDS_WITHOUT_A_COLLECTION; i++) {
    sleep(1);
    long now = GC_get_gc_no();
    still = now == collections ? still + 1 : 0;
    collections = now;
  }
  int outcome = still == SECONDS_WITHOUT_A_COLLECTION ? HUNG : wakes_slowed() ? FINISHED : NOT_SLOWED;
  printf("%s: %ld collections, %d more marking threads, %ld wakes slowed\n", outcome == HUNG ? "hung" : "did not hang", collections, GC_get_parallel(), wakes_slowed());
  fflush(stdout);
  _exit(outcome);
  return unused;
}

int main(int argc, char **argv) {
  if (argc != 2) return 2;
  seconds = atoi(argv[1]);
  GC_INIT();
  GC_allow_register_threads();
  pthread_t thread;
  pthread_create(&thread, 0, watch, 0);
  for (int i = 0; i < ALLOCATING_THREADS; i++) GC_pthread_create(&thread, 0, allocate, 0);
  GC_pthread_create(&thread, 0, collect, 0);
  for (;;) pause();
}
