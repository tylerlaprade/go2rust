#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <sys/sysctl.h>
#include <time.h>
#include <unistd.h>
int main() {
  size_t page = getpagesize(), n = 4096, size = (size_t)1 << 30;
  char *stack = mmap(0, size, PROT_READ | PROT_WRITE, MAP_ANON | MAP_PRIVATE, -1, 0), *top = stack + size;
  char *flags = malloc(size / page);
  for (size_t i = 1; i <= n; i++) top[-(long)(i * page)] = (char)i;
  uint64_t ram; size_t len = sizeof ram; sysctlbyname("hw.memsize", &ram, &len, 0, 0);
  uint64_t x = 88172645463325252ull, limit = ram + ram / 2; time_t at = time(0); size_t out = 0;
  for (uint64_t used = 0; used < limit && time(0) - at < 240; used += 64 << 20) {
    uint64_t *m = mmap(0, 64 << 20, PROT_READ | PROT_WRITE, MAP_ANON | MAP_PRIVATE, -1, 0);
    for (size_t i = 0; i < (64 << 20) / 8; i++) { if (i % 4 == 0) { x ^= x << 13; x ^= x >> 7; x ^= x << 17; } m[i] = i % 4 == 0 ? x : 0; }
    mincore(stack, size, flags);
    size_t in = 0, neither = 0, untouched = 0; out = 0;
    for (size_t i = 0; i < size / page; i++) {
      int f = flags[i] & 0xff, touched = i >= size / page - n;
      if (touched) { in += f & 1; out += !(f & 1) && f & 0x20; neither += !(f & 0x21); } else untouched += (f & 0x21) != 0;
    }
    if (neither || untouched || out > n / 2) { printf("TIME pages: after %llu MB, in %zu, out %zu, neither %zu, untouched but reported %zu\n", used >> 20, in, out, neither, untouched); break; }
  }
  printf("TIME pages: ended with %zu paged out of %zu\n", out, n);
}
