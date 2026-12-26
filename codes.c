#include <mach/mach.h>
#include <pthread.h>
#include <stdio.h>
#include <sys/sysctl.h>
static void *spin(void *p) { for (;;) __asm__ volatile("" ::: "memory"); }
int main(void) {
  pthread_t t; pthread_create(&t, 0, spin, 0);
  mach_port_t port = pthread_mach_thread_np(t);
  int translated = 0; size_t n = sizeof translated;
  sysctlbyname("sysctl.proc_translated", &translated, &n, 0, 0);
  int want[][2] = {{20, 611}, {17, 211}, {5, 131}, {99, 131}};
  for (int i = 0; i < 4; i++) {
    static unsigned state[2048]; unsigned words = want[i][1];
    int r = thread_get_state(port, want[i][0], (thread_state_t)state, &words);
    printf("translated %d flavor %d words %d: code %d words %u\n", translated, want[i][0], want[i][1], r, words);
  }
  printf("dead port: %d\n", ({unsigned s[611], w = 131; thread_get_state(0x7777, 5, s, &w);}));
}
