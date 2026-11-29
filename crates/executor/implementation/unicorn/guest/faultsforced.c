// Faults whose signal is blocked or ignored end the process (Linux resets the action and lets the
// signal through); a handled one runs its handler. SIGBUS for a misaligned program counter
// (BUS_ADRALN) and for a load past a file mapping's end (BUS_ADRERR): the code, the address, the
// frame's fault address and its syndrome's class. Each case runs in a child of its own. (A
// misaligned stack pointer is left out: the stand-in does not fault on one.) A read and a write
// past a read-only file mapping's end: SIGBUS and SIGSEGV, with the syndrome's write bit; and the
// syndrome's status for a write to a read-only page and a read of one that allows nothing.
#define _GNU_SOURCE
#include <signal.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <ucontext.h>
#include <unistd.h>

#define ESR_MAGIC 0x45535201u

struct record_head {
    uint32_t magic;
    uint32_t size;
};

static char alternate[65536] __attribute__((aligned(16)));

static void skip(int signal, siginfo_t *info, void *context) {
    (void)signal;
    (void)info;
    ((ucontext_t *)context)->uc_mcontext.pc += 4;
    write(1, "  the handler ran\n", 18);
}

static void fault(void) { *(volatile int *)0x1230 = 1; }

static void segv_case(const char *label, int how) {
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        struct sigaction action = {0};
        action.sa_sigaction = skip;
        action.sa_flags = SA_SIGINFO;
        sigaction(SIGSEGV, &action, 0);
        if (how == 1) {
            sigset_t segv;
            sigemptyset(&segv);
            sigaddset(&segv, SIGSEGV);
            sigprocmask(SIG_BLOCK, &segv, 0);
        } else if (how == 2) {
            signal(SIGSEGV, SIG_IGN);
        }
        fault();
        _exit(0);
    }
    int status = 0;
    waitpid(child, &status, 0);
    printf("%s: %s %d\n", label, WIFSIGNALED(status) ? "killed by" : "exited",
           WIFSIGNALED(status) ? WTERMSIG(status) : WEXITSTATUS(status));
}

static volatile int bus_code, esr_class, frame_address_zero, at_target;
static volatile uint64_t resume_at, target;

static void on_bus(int signal, siginfo_t *info, void *context) {
    (void)signal;
    ucontext_t *uc = context;
    bus_code = info->si_code;
    at_target = (uint64_t)info->si_addr == target;
    frame_address_zero = uc->uc_mcontext.fault_address == 0;
    esr_class = -1;
    char *at = (char *)uc->uc_mcontext.__reserved;
    for (int records = 0; records < 8; records++) {
        struct record_head *head = (struct record_head *)at;
        if (head->magic == 0 || head->size == 0)
            break;
        if (head->magic == ESR_MAGIC)
            esr_class = (int)(*(uint64_t *)(at + 8) >> 26);
        at += head->size;
    }
    uc->uc_mcontext.pc = resume_at;
}

// A misaligned program counter (SIGBUS, BUS_ADRALN), or a load past the end of a file mapping
// (SIGBUS, BUS_ADRERR), with the handler on an alternate stack.
static void bus_case(const char *label, int past_end) {
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        stack_t given = {.ss_sp = alternate, .ss_size = sizeof alternate, .ss_flags = 0};
        sigaltstack(&given, 0);
        struct sigaction action = {0};
        action.sa_sigaction = on_bus;
        action.sa_flags = SA_SIGINFO | SA_ONSTACK;
        sigaction(SIGBUS, &action, 0);
        if (past_end) {
            int fd = open("/tmp/short", O_CREAT | O_TRUNC | O_RDWR, 0600);
            write(fd, "x", 1);
            char *mapped = mmap(0, 8192, PROT_READ, MAP_SHARED, fd, 0);
            target = (uint64_t)(mapped + 4096);
            __asm__ volatile("adr x10, 1f\n"
                             "str x10, %[resume]\n"
                             "ldrb w11, [%[at]]\n"
                             "1:\n"
                             : [resume] "=m"(resume_at)
                             : [at] "r"(mapped + 4096)
                             : "x10", "x11", "memory");
            unlink("/tmp/short");
        } else {
            // A branch to an address two bytes into an instruction.
            __asm__ volatile("adr x10, 1f\n"
                             "str x10, %[resume]\n"
                             "add x11, x10, #2\n"
                             "str x11, %[target]\n"
                             "br x11\n"
                             "1:\n"
                             : [resume] "=m"(resume_at), [target] "=m"(target)
                             :
                             : "x10", "x11", "memory");
        }
        char text[160];
        int length = snprintf(text, sizeof text,
                              "%s: code %d, at the address %d, frame fault address 0 %d, class %x\n",
                              label, bus_code, at_target, frame_address_zero, esr_class);
        write(1, text, length);
        _exit(0);
    }
    int status = 0;
    waitpid(child, &status, 0);
    if (WIFSIGNALED(status))
        printf("%s: killed by %d\n", label, WTERMSIG(status));
}

// A write to a read-only file mapping past the file's end: the access is not allowed, so it is
// SIGSEGV (SEGV_ACCERR), not SIGBUS. A read there is SIGBUS. Each reports the syndrome's write bit.
static volatile int segv_signal, segv_code, write_bit, status_bits;
static void on_segv(int signal, siginfo_t *info, void *context) {
    ucontext_t *uc = context;
    segv_signal = signal;
    segv_code = info->si_code;
    write_bit = -1;
    char *at = (char *)uc->uc_mcontext.__reserved;
    for (int records = 0; records < 8; records++) {
        struct record_head *head = (struct record_head *)at;
        if (head->magic == 0 || head->size == 0)
            break;
        if (head->magic == ESR_MAGIC) {
            write_bit = (int)((*(uint64_t *)(at + 8) >> 6) & 1);
            status_bits = (int)(*(uint64_t *)(at + 8) & 0x3f);
        }
        at += head->size;
    }
    uc->uc_mcontext.pc += 4;
}

static void past_end_case(const char *label, int write_it) {
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        struct sigaction action = {0};
        action.sa_sigaction = on_segv;
        action.sa_flags = SA_SIGINFO;
        sigaction(SIGSEGV, &action, 0);
        sigaction(SIGBUS, &action, 0);
        int fd = open("/tmp/short", O_CREAT | O_TRUNC | O_RDWR, 0600);
        write(fd, "x", 1);
        volatile char *mapped = mmap(0, 8192, PROT_READ, MAP_SHARED, fd, 0);
        if (write_it)
            mapped[4096] = 1;
        else
            (void)mapped[4096];
        unlink("/tmp/short");
        char text[96];
        int length = snprintf(text, sizeof text, "%s: signal %d code %d, write bit %d\n", label,
                              segv_signal, segv_code, write_bit);
        write(1, text, length);
        _exit(0);
    }
    waitpid(child, 0, 0);
}

// A write to a read-only page already read, and a read of a page that allows nothing beside a
// touched one: the syndrome's status (a permission fault and a translation fault, each at the
// last level of the tables).
static void status_case(const char *label, int none) {
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        struct sigaction action = {0};
        action.sa_sigaction = on_segv;
        action.sa_flags = SA_SIGINFO;
        sigaction(SIGSEGV, &action, 0);
        volatile char *two = mmap(0, 8192, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
        two[0] = 1;
        two[4096] = 1;
        if (none) {
            mprotect((void *)(two + 4096), 4096, PROT_NONE);
            (void)two[4096];
        } else {
            mprotect((void *)two, 4096, PROT_READ);
            (void)two[0];
            two[0] = 2;
        }
        char text[96];
        int length = snprintf(text, sizeof text, "%s: signal %d code %d, status %x\n", label,
                              segv_signal, segv_code, status_bits);
        write(1, text, length);
        _exit(0);
    }
    waitpid(child, 0, 0);
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    segv_case("a fault with a handler", 0);
    segv_case("a fault whose signal is blocked", 1);
    segv_case("a fault whose signal is ignored", 2);
    bus_case("a misaligned program counter", 0);
    bus_case("a load past a file mapping's end", 1);
    past_end_case("a read past a read-only file mapping's end", 0);
    past_end_case("a write past a read-only file mapping's end", 1);
    status_case("a write to a read-only page", 0);
    status_case("a read of a page that allows nothing", 1);
    return 0;
}
