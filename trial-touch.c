#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <time.h>
#define SIZE (1ul << 30)
#define PART (SIZE / 16)
static double now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec / 1e9; }
struct one { char *top; double parts[16]; };
static void *fill(void *p) {
    struct one *o = p; char *at = o->top; double before = now();
    for (int i = 0; i < 16; i++) {
        for (size_t n = 0; n < PART; n += 4096) { at -= 4096; *(volatile char *)at = 1; }
        double t = now(); o->parts[i] = t - before; before = t;
    }
    return 0;
}
static char *map(size_t n) {
    char *p = mmap(0, n, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANON | MAP_NORESERVE, -1, 0);
    if (p == MAP_FAILED) { perror("mmap"); exit(1); }
    return p;
}
int main(int argc, char **argv) {
    struct one o[2]; pthread_t t[2]; double at = now();
    if (argc > 1 && !strcmp(argv[1], "shared")) { char *p = map(64 * SIZE); o[0].top = p + 64 * SIZE; o[1].top = p + 63 * SIZE; }
    else { o[0].top = map(SIZE) + SIZE; o[1].top = map(SIZE) + SIZE; }
    for (int i = 0; i < 2; i++) pthread_create(&t[i], 0, fill, &o[i]);
    for (int i = 0; i < 2; i++) pthread_join(t[i], 0);
    struct rusage u; getrusage(RUSAGE_SELF, &u);
    printf("%.2f system %ld.%02d;", now() - at, (long)u.ru_stime.tv_sec, (int)u.ru_stime.tv_usec / 10000);
    for (int i = 0; i < 2; i++) { for (int k = 0; k < 16; k++) printf(" %.2f", o[i].parts[k]); printf(i ? "\n" : " |"); }
}
