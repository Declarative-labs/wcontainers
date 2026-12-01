/* What the earlier-action test's children preload, set before main: handlers of one argument, each ending the process
   with a status of its own (for SIGTRAP at once; for SIGSEGV after faulting inside itself once), one for SIGBUS that
   uses all but one of a run signal stack's frames, and, where a variable asks for each, rounding toward zero and SIGILL
   ignored, with a handler of SIGWINCH that runs an undefined instruction and a check at the process's end that SIGILL
   is still ignored; where a variable asks, a handler of SIGILL of three arguments, which ends the process with a status
   of its own when what it is given is the signal this process sent itself, and with another when it is not. */
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/auxv.h>
#include <unistd.h>

enum {
    ONE_ARGUMENT_EXIT = 71,
    FAULTED_TWICE_EXIT = 72,
    NEVER_FAULTED_EXIT = 73,
    NOT_IGNORED_EXIT = 74,
    INFORMED_EXIT = 75,
    MISINFORMED_EXIT = 76
};

/* The frames of AT_MINSIGSTKSZ bytes a prepared thread's signal stack holds, as the Linux process interface states, and
   the stride at which the SIGBUS handler touches what it uses, below a page. */
enum { RUN_SIGNAL_FRAMES = 8, TOUCH_STRIDE = 64 };

/* An address in the page at zero, which no process maps, written through a plain integer so that the compiler keeps
   the store. */
static const uintptr_t UNMAPPED = 0x10;

/* The variables that ask for rounding toward zero and for SIGILL ignored, and FPCR's rounding field set so (RMode, bits
   22 and 23). */
static const char ROUND_TOWARD_ZERO_VARIABLE[] = "WCONTAINERS_ROUND_TOWARD_ZERO";
static const char IGNORE_ILLEGAL_VARIABLE[] = "WCONTAINERS_IGNORE_ILLEGAL";
static const char INFORMED_ILLEGAL_VARIABLE[] = "WCONTAINERS_INFORMED_ILLEGAL";
static const uint64_t ROUND_TOWARD_ZERO = 3ull << 22;

static volatile int faults;

static void taken(int signal) {
    (void)signal;
    _exit(ONE_ARGUMENT_EXIT);
}

static void faulted(int signal) {
    (void)signal;
    faults += 1;
    if (faults == 1) {
        *(volatile int *)UNMAPPED = 0;
        _exit(NEVER_FAULTED_EXIT);
    }
    _exit(FAULTED_TWICE_EXIT);
}

/* Writes the signal stack's size and AT_MINSIGSTKSZ to standard output, then uses all but one of the stack's frames,
   from the top down, so that a stack too small faults at its guard page, and returns. */
static void deep(int signal) {
    (void)signal;
    stack_t stack = {0};
    sigaltstack(0, &stack);
    unsigned long frame = getauxval(AT_MINSIGSTKSZ);
    char line[64];
    int length = snprintf(line, sizeof line, "signal stack %zu %lu\n", stack.ss_size, frame);
    write(STDOUT_FILENO, line, (size_t)length);
    size_t used = (RUN_SIGNAL_FRAMES - 1) * frame;
    volatile unsigned char area[used];
    for (size_t at = used; at > 0; at = at > TOUCH_STRIDE ? at - TOUCH_STRIDE : 0) {
        area[at - 1] = 1;
    }
    area[0] = 1;
}

/* Runs an undefined instruction (UDF #0, https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/UDF--Permanently-undefined-),
   which raises SIGILL. */
static void undefined(int signal) {
    (void)signal;
    __asm__ volatile(".inst 0x00000000");
}

/* Ends the process with INFORMED_EXIT when the information and context are those of SIGILL sent by this process to
   itself with tgkill (SI_TKILL, sigaction(2)), and with MISINFORMED_EXIT otherwise. */
static void informed(int signal, siginfo_t *info, void *context) {
    int sent = info != 0 && context != 0 && info->si_signo == signal && signal == SIGILL &&
               info->si_code == SI_TKILL && info->si_pid == getpid();
    _exit(sent ? INFORMED_EXIT : MISINFORMED_EXIT);
}

static void install_one(int signal, void (*handler)(int)) {
    struct sigaction action = {0};
    action.sa_handler = handler;
    sigemptyset(&action.sa_mask);
    sigaction(signal, &action, 0);
}

__attribute__((constructor)) static void install(void) {
    install_one(SIGTRAP, taken);
    install_one(SIGSEGV, faulted);
    install_one(SIGBUS, deep);
    if (getenv(IGNORE_ILLEGAL_VARIABLE)) {
        signal(SIGILL, SIG_IGN);
        install_one(SIGWINCH, undefined);
    }
    if (getenv(INFORMED_ILLEGAL_VARIABLE)) {
        struct sigaction action = {0};
        action.sa_sigaction = informed;
        action.sa_flags = SA_SIGINFO;
        sigemptyset(&action.sa_mask);
        sigaction(SIGILL, &action, 0);
    }
    if (getenv(ROUND_TOWARD_ZERO_VARIABLE)) {
        uint64_t control;
        __asm__ volatile("mrs %0, fpcr" : "=r"(control));
        __asm__ volatile("msr fpcr, %0" : : "r"(control | ROUND_TOWARD_ZERO));
    }
}

/* Ends the process with its own status where SIGILL was ignored before main and is not at its end. */
__attribute__((destructor)) static void check_ignored(void) {
    struct sigaction action = {0};
    if (getenv(IGNORE_ILLEGAL_VARIABLE) && sigaction(SIGILL, 0, &action) == 0 && action.sa_handler != SIG_IGN) {
        _exit(NOT_IGNORED_EXIT);
    }
}
