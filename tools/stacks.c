#include <dlfcn.h>
#include <fcntl.h>
#include <mach-o/dyld.h>
#include <mach/mach.h>
#include <pthread.h>
#include <signal.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ucontext.h>
#include <unistd.h>

#define FRAMES 60

static const void *program;
static int out = -1;
static atomic_flag asked = ATOMIC_FLAG_INIT;

static void line(const char *key, unsigned long value) {
  char text[64];
  int n = 0;
  while (*key) text[n++] = *key++;
  text[n++] = ' ';
  text[n++] = '0';
  text[n++] = 'x';
  for (int i = 60; i >= 0; i -= 4) text[n++] = "0123456789abcdef"[(value >> i) & 15];
  text[n++] = '\n';
  write(out, text, n);
}

static void ask_other_threads(int signal_number) {
  thread_act_array_t threads;
  mach_msg_type_number_t count;
  if (task_threads(mach_task_self(), &threads, &count) != KERN_SUCCESS) return;
  for (unsigned i = 0; i < count; i++) {
    pthread_t each = pthread_from_mach_thread_np(threads[i]);
    if (each && each != pthread_self()) pthread_kill(each, signal_number);
  }
}

static void show(int signal_number, siginfo_t *info, void *context) {
  (void)info;
  ucontext_t *user = context;
#if defined(__x86_64__)
  unsigned long pc = user->uc_mcontext->__ss.__rip, fp = user->uc_mcontext->__ss.__rbp;
#else
  unsigned long pc = user->uc_mcontext->__ss.__pc, fp = user->uc_mcontext->__ss.__fp;
#endif
  unsigned long at[FRAMES];
  int n = 0;
  at[n++] = pc;
  while (n < FRAMES && fp > 4096 && !(fp & 7)) {
    unsigned long *frame = (unsigned long *)fp;
    at[n++] = frame[1] & 0x7fffffffffffUL;
    if (frame[0] <= fp) break;
    fp = frame[0];
  }
  unsigned long self = pthread_mach_thread_np(pthread_self());
  char key[32] = "frame-";
  int k = 6;
  for (int i = 28; i >= 0; i -= 4) key[k++] = "0123456789abcdef"[(self >> i) & 15];
  key[k] = 0;
  line("process", getpid());
  line("program", (unsigned long)program);
  for (int i = 0; i < n; i++) line(key, at[i]);
  if (!atomic_flag_test_and_set(&asked)) ask_other_threads(signal_number);
}

__attribute__((constructor)) static void listen(void) {
  const char *path = getenv("STACKS_OUT");
  if (!path) return;
  for (unsigned i = 0; i < _dyld_image_count(); i++)
    if (_dyld_get_image_header(i)->filetype == 2) program = _dyld_get_image_header(i);
  int fd = open(path, O_WRONLY | O_CREAT | O_APPEND, 0644);
  out = fcntl(fd, F_DUPFD_CLOEXEC, 200);
  close(fd);
  struct sigaction action;
  memset(&action, 0, sizeof action);
  action.sa_sigaction = show;
  action.sa_flags = SA_SIGINFO | SA_RESTART;
  sigfillset(&action.sa_mask);
  sigaction(SIGEMT, &action, 0);
}
