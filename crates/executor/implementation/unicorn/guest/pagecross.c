// Accesses that cross from one page into the next, on initialized data the program has not
// touched: an 8 byte load across two untouched pages, an 8 byte store from a touched page into an
// untouched one, a 16 byte pair load, and, in a forked child (whose pages are copied on write), a
// store across two pages again. Prints what each read and what the pages hold after.
#define _GNU_SOURCE
#include <stdint.h>
#include <stdio.h>
#include <sys/wait.h>
#include <unistd.h>

#define PAGE 4096

// Initialized, so its bytes come from the program file: i * 7 + 1 at offset i, in the 16 bytes
// around each page boundary an access crosses.
#define AT(o) [o] = (unsigned char)((o) * 7 + 1)
#define AROUND(p)                                                                                  \
    AT(p - 8), AT(p - 7), AT(p - 6), AT(p - 5), AT(p - 4), AT(p - 3), AT(p - 2), AT(p - 1), AT(p),  \
        AT(p + 1), AT(p + 2), AT(p + 3), AT(p + 4), AT(p + 5), AT(p + 6), AT(p + 7)

static unsigned char pages[8 * PAGE] __attribute__((aligned(PAGE))) = {
    AROUND(2 * PAGE), AROUND(4 * PAGE), AROUND(6 * PAGE), AROUND(7 * PAGE)};

static uint64_t load8(void *at) {
    uint64_t value;
    __asm__ volatile("ldr %0, [%1]" : "=r"(value) : "r"(at) : "memory");
    return value;
}

static void store8(void *at, uint64_t value) {
    __asm__ volatile("str %0, [%1]" : : "r"(value), "r"(at) : "memory");
}

static void load16(void *at, uint64_t *first, uint64_t *second) {
    __asm__ volatile("ldp %0, %1, [%2]" : "=r"(*first), "=r"(*second) : "r"(at) : "memory");
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    printf("an 8 byte load across pages 1 and 2: %016llx\n",
           (unsigned long long)load8(pages + 2 * PAGE - 4));
    pages[4 * PAGE - 100] = 1;
    store8(pages + 4 * PAGE - 4, 0x0102030405060708ULL);
    printf("an 8 byte store from page 3 into page 4: %016llx, page 4 then %02x %02x %02x\n",
           (unsigned long long)load8(pages + 4 * PAGE - 4), pages[4 * PAGE], pages[4 * PAGE + 3],
           pages[4 * PAGE + 4]);
    uint64_t first, second;
    load16(pages + 6 * PAGE - 8, &first, &second);
    printf("a 16 byte pair load across pages 5 and 6: %016llx %016llx\n",
           (unsigned long long)first, (unsigned long long)second);
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        store8(pages + 7 * PAGE - 4, 0x1112131415161718ULL);
        printf("a forked child's store across pages 6 and 7: %016llx, page 7 then %02x\n",
               (unsigned long long)load8(pages + 7 * PAGE - 4), pages[7 * PAGE + 4]);
        _exit(0);
    }
    waitpid(child, 0, 0);
    printf("the parent's word there after: %016llx\n",
           (unsigned long long)load8(pages + 7 * PAGE - 4));
    return 0;
}
