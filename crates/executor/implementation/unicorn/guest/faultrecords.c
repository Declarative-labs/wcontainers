// The fault record of every fault signal's frame: whether it holds an ESR record, the record's class
// and write bit, and the frame's fault address. Each fault signal alone (SIGSEGV, SIGBUS for a
// misaligned program counter, SIGILL, SIGTRAP from brk, SIGSYS from a filter's SECCOMP_RET_TRAP),
// a sent SIGUSR1, and each after an earlier fault of the same thread, of the thread that made it
// (a fork child, a new thread) or after a SIGILL. Each case runs in a child of its own.
#define _GNU_SOURCE
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <pthread.h>
#include <signal.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <ucontext.h>
#include <unistd.h>

#define ESR_MAGIC 0x45535201u

// Where the handler sends the thread back to past a fault; 0 leaves it where it was.
static volatile uint64_t resume_at;

static void on_signal(int signal, siginfo_t *info, void *context) {
    ucontext_t *uc = context;
    unsigned char *at = (unsigned char *)uc->uc_mcontext.__reserved;
    int esr = 0;
    uint64_t value = 0;
    for (int records = 0; records < 64; records++) {
        uint32_t magic, size;
        memcpy(&magic, at, 4);
        memcpy(&size, at + 4, 4);
        if (magic == 0 || size == 0)
            break;
        if (magic == ESR_MAGIC) {
            esr = 1;
            memcpy(&value, at + 8, 8);
        }
        at += size;
    }
    char text[160];
    int length = snprintf(text, sizeof text,
                          "  signal %d code %d: esr record %d class %llx write %d fault address %llx\n",
                          signal, info->si_code, esr, (unsigned long long)(value >> 26),
                          (int)((value >> 6) & 1), (unsigned long long)uc->uc_mcontext.fault_address);
    write(1, text, length);
    if (resume_at)
        uc->uc_mcontext.pc = resume_at;
}

static void segv(void) {
    __asm__ volatile("adr x10, 1f\n"
                     "str x10, %[resume]\n"
                     "mov x11, #0x1230\n"
                     "str w11, [x11]\n"
                     "1:\n"
                     : [resume] "=m"(resume_at)
                     :
                     : "x10", "x11", "memory");
}

// A branch to an address two bytes into an instruction.
static void bus(void) {
    __asm__ volatile("adr x10, 1f\n"
                     "str x10, %[resume]\n"
                     "add x11, x10, #2\n"
                     "br x11\n"
                     "1:\n"
                     : [resume] "=m"(resume_at)
                     :
                     : "x10", "x11", "memory");
}

static void ill(void) {
    __asm__ volatile("adr x10, 1f\n"
                     "str x10, %[resume]\n"
                     ".inst 0x00000000\n"
                     "1:\n"
                     : [resume] "=m"(resume_at)
                     :
                     : "x10", "memory");
}

static void trap(void) {
    __asm__ volatile("adr x10, 1f\n"
                     "str x10, %[resume]\n"
                     "brk #0\n"
                     "1:\n"
                     : [resume] "=m"(resume_at)
                     :
                     : "x10", "memory");
}

static void usr1(void) {
    resume_at = 0;
    syscall(SYS_tgkill, getpid(), syscall(SYS_gettid), SIGUSR1);
}

// getppid answers SIGSYS once a filter traps it.
static void sys(void) {
    struct sock_filter code[] = {
        BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, nr)),
        BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_getppid, 0, 1),
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_TRAP),
        BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
    };
    struct sock_fprog program = {sizeof code / sizeof code[0], code};
    prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0);
    syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER, 0, &program);
    resume_at = 0;
    syscall(SYS_getppid);
}

static void handle_all(void) {
    struct sigaction action = {0};
    action.sa_sigaction = on_signal;
    action.sa_flags = SA_SIGINFO | SA_NODEFER;
    int signals[] = {SIGSEGV, SIGBUS, SIGILL, SIGTRAP, SIGSYS, SIGUSR1};
    for (unsigned i = 0; i < sizeof signals / sizeof signals[0]; i++)
        sigaction(signals[i], &action, 0);
}

static void wait_for(pid_t child) {
    int status = 0;
    waitpid(child, &status, __WALL);
    if (WIFSIGNALED(status))
        printf("  killed by %d\n", WTERMSIG(status));
}

// `first`, then `second`, in one thread of a child.
static void in_child(const char *label, void (*first)(void), void (*second)(void)) {
    printf("%s\n", label);
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        handle_all();
        first();
        if (second)
            second();
        _exit(0);
    }
    wait_for(child);
}

// A fault, then a SIGUSR1 in a fork child of the thread that faulted.
static void in_fork_child(void) {
    printf("SIGSEGV, then SIGUSR1 in a fork child\n");
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        handle_all();
        segv();
        pid_t grandchild = fork();
        if (grandchild == 0) {
            usr1();
            _exit(0);
        }
        wait_for(grandchild);
        _exit(0);
    }
    wait_for(child);
}

static void *new_thread(void *unused) {
    usr1();
    return unused;
}

// A fault, then a SIGUSR1 in a thread the faulted thread makes.
static void in_new_thread(void) {
    printf("SIGSEGV, then SIGUSR1 in a new thread\n");
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        handle_all();
        segv();
        pthread_t thread;
        pthread_create(&thread, 0, new_thread, 0);
        pthread_join(thread, 0);
        _exit(0);
    }
    wait_for(child);
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    in_child("SIGSEGV", segv, 0);
    in_child("SIGBUS", bus, 0);
    in_child("SIGILL", ill, 0);
    in_child("SIGTRAP", trap, 0);
    in_child("SIGSYS", sys, 0);
    in_child("SIGUSR1", usr1, 0);
    in_child("SIGSEGV, then SIGTRAP", segv, trap);
    in_child("SIGSEGV, then SIGILL", segv, ill);
    in_child("SIGSEGV, then SIGSYS", segv, sys);
    in_child("SIGSEGV, then SIGUSR1", segv, usr1);
    in_child("SIGBUS, then SIGUSR1", bus, usr1);
    in_child("SIGBUS, then SIGTRAP", bus, trap);
    in_child("SIGILL, then SIGUSR1", ill, usr1);
    in_child("SIGTRAP, then SIGUSR1", trap, usr1);
    in_fork_child();
    in_new_thread();
    return 0;
}
