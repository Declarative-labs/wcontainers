// A process sharing this one's handlers and memory (CLONE_SIGHAND | CLONE_VM) takes a fault whose
// handler's frame cannot be written (its alternate stack is not accessible): it ends with SIGSEGV,
// and the handler table it shares has SIGSEGV's action set back to the default, the others kept
// (`force_sigsegv`).
#define _GNU_SOURCE
#include <sched.h>
#include <signal.h>
#include <stdio.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

static char stack[1 << 16] __attribute__((aligned(16)));

// clone as the system call makes it: the child runs `fn` on `top`, then ends with its result.
static long raw_clone(long flags, void *top, int (*fn)(void)) {
    register long x0 __asm__("x0") = flags;
    register long x1 __asm__("x1") = (long)top;
    register long x2 __asm__("x2") = 0;
    register long x3 __asm__("x3") = 0;
    register long x4 __asm__("x4") = 0;
    register long x8 __asm__("x8") = SYS_clone;
    register long x9 __asm__("x9") = (long)fn;
    __asm__ volatile("svc #0\n"
                     "cbnz x0, 1f\n"
                     "blr x9\n"
                     "mov x8, #93\n"
                     "svc #0\n"
                     "1:\n"
                     : "+r"(x0)
                     : "r"(x1), "r"(x2), "r"(x3), "r"(x4), "r"(x8), "r"(x9)
                     : "memory", "x30");
    return x0;
}

static void handler(int signal) { (void)signal; }

static int faults_on_a_bad_stack(void) {
    void *closed = mmap(0, 1 << 16, PROT_NONE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    stack_t alternate = {.ss_sp = closed, .ss_size = 1 << 16, .ss_flags = 0};
    sigaltstack(&alternate, 0);
    struct sigaction action = {0};
    action.sa_handler = handler;
    action.sa_flags = SA_ONSTACK;
    sigaction(SIGSEGV, &action, 0);
    *(volatile int *)0 = 1;
    return 0;
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    signal(SIGUSR2, handler);
    fflush(stdout);
    long child = raw_clone(CLONE_VM | CLONE_SIGHAND | SIGCHLD, stack + sizeof stack,
                           faults_on_a_bad_stack);
    int status = 0;
    waitpid(child, &status, 0);
    printf("sharer: killed %d\n", WIFSIGNALED(status) ? WTERMSIG(status) : -1);
    struct sigaction now;
    sigaction(SIGSEGV, 0, &now);
    printf("SIGSEGV's action is the default: %d\n", now.sa_handler == SIG_DFL);
    sigaction(SIGUSR2, 0, &now);
    printf("SIGUSR2's handler kept: %d\n", now.sa_handler == handler);
    return 0;
}
