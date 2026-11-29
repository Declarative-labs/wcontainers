// A thread's end stores 0 at its child-tid address (set_tid_address) when a fatal signal taken
// from its queue ends it: a child on this process's memory names a word in a page nothing has
// touched yet, then takes SIGQUIT (which would dump core; the core size limit is 0), or a
// SIGTERM it blocked when sent and then unblocks. This process reads the words after.
#define _GNU_SOURCE
#include <sched.h>
#include <signal.h>
#include <stdio.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

#define PAGE 4096

// Initialized, so their bytes come from the program file; one page each.
static int quit_words[PAGE / sizeof(int)] __attribute__((aligned(PAGE))) = {[0] = 77, [1] = 78};
static int term_words[PAGE / sizeof(int)] __attribute__((aligned(PAGE))) = {[0] = 87, [1] = 88};

static char stack[1 << 16] __attribute__((aligned(16)));

// clone(CLONE_VM | SIGCHLD) on its own stack: the child names `word`, blocks `blocked` (a mask,
// possibly 0), sends itself `signal`, unblocks everything and waits for its end.
static long sharer(int *word, unsigned long blocked, int signal) {
    static unsigned long mask, none;
    mask = blocked;
    none = 0;
    register long x0 __asm__("x0") = CLONE_VM | SIGCHLD;
    register long x1 __asm__("x1") = (long)(stack + sizeof stack);
    register long x2 __asm__("x2") = 0;
    register long x3 __asm__("x3") = 0;
    register long x4 __asm__("x4") = 0;
    register long x8 __asm__("x8") = SYS_clone;
    register long x9 __asm__("x9") = (long)word;
    register long x10 __asm__("x10") = signal;
    register long x11 __asm__("x11") = (long)&mask;
    register long x12 __asm__("x12") = (long)&none;
    __asm__ volatile("svc #0\n"
                     "cbnz x0, 1f\n"
                     "mov x0, x9\n"
                     "mov x8, %[set_tid]\n"
                     "svc #0\n"
                     "mov x0, #0\n"
                     "mov x1, x11\n"
                     "mov x2, #0\n"
                     "mov x3, #8\n"
                     "mov x8, %[mask_call]\n"
                     "svc #0\n"
                     "mov x8, %[getpid]\n"
                     "svc #0\n"
                     "mov x1, x10\n"
                     "mov x8, %[kill]\n"
                     "svc #0\n"
                     "mov x0, #2\n"
                     "mov x1, x12\n"
                     "mov x2, #0\n"
                     "mov x3, #8\n"
                     "mov x8, %[mask_call]\n"
                     "svc #0\n"
                     "2: b 2b\n"
                     "1:\n"
                     : "+r"(x0)
                     : "r"(x1), "r"(x2), "r"(x3), "r"(x4), "r"(x8), "r"(x9), "r"(x10), "r"(x11),
                       "r"(x12), [set_tid] "i"(SYS_set_tid_address), [getpid] "i"(SYS_getpid),
                       [kill] "i"(SYS_kill), [mask_call] "i"(SYS_rt_sigprocmask)
                     : "memory");
    return x0;
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    int status = 0;
    long child = sharer(quit_words, 0, SIGQUIT);
    waitpid(child, &status, 0);
    printf("SIGQUIT: killed by %d\n", WIFSIGNALED(status) ? WTERMSIG(status) : -1);
    printf("  its child-tid word after: %d, the next %d\n", quit_words[0], quit_words[1]);
    child = sharer(term_words, 1UL << (SIGTERM - 1), SIGTERM);
    waitpid(child, &status, 0);
    printf("SIGTERM blocked, then unblocked: killed by %d\n",
           WIFSIGNALED(status) ? WTERMSIG(status) : -1);
    printf("  its child-tid word after: %d, the next %d\n", term_words[0], term_words[1]);
    return 0;
}
