// clone's refusals and what a child process gets: the flag combinations Linux refuses with EINVAL
// (each asked with a stack of its own, so that a child a wrong kernel makes ends at once), a
// child's own copy of the signal handlers, a fork that returns while its child still runs, a
// process on the caller's memory and a thread given a child-tid address without
// CLONE_CHILD_CLEARTID, the alternate signal stacks of that process and of a new thread, a thread
// made without CLONE_PIDFD (no descriptor for it), a child's own semaphore adjustments, undone
// when it ends, a child's exit signal other than SIGCHLD, a process child given a thread pointer or
// asked to write its number, a parent-tid word without its flag, a child of a parent with
// SCHED_RESET_ON_FORK, a wait for a process group, and CLONE_PARENT from a child. Run without the
// seccomp filter, which would refuse the namespace flags first.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/sem.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

#ifndef SCHED_RESET_ON_FORK
#define SCHED_RESET_ON_FORK 0x40000000
#endif

#ifndef CLONE_PIDFD
#define CLONE_PIDFD 0x1000
#endif

static char stack[1 << 16] __attribute__((aligned(16)));
static char alternate[1 << 16] __attribute__((aligned(16)));
static volatile int child_tid, disabled;

// clone as the system call makes it: the child runs `fn` on `top`, then ends with its result.
static long raw_clone(long flags, void *top, void *ptid, volatile int *ctid, int (*fn)(void)) {
    register long x0 __asm__("x0") = flags;
    register long x1 __asm__("x1") = (long)top;
    register long x2 __asm__("x2") = (long)ptid;
    register long x3 __asm__("x3") = 0;
    register long x4 __asm__("x4") = (long)ctid;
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

static int end_at_once(void) { return 0; }

// clone with a thread pointer: as raw_clone, with `tls` for CLONE_SETTLS.
static long raw_clone_tls(long flags, void *top, long tls, int (*fn)(void)) {
    register long x0 __asm__("x0") = flags;
    register long x1 __asm__("x1") = (long)top;
    register long x2 __asm__("x2") = 0;
    register long x3 __asm__("x3") = tls;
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

// Ends with 7 if the child-tid word holds this process's number, 8 if not.
static int own_number_written(void) { return child_tid == syscall(SYS_getpid) ? 7 : 8; }

#define GIVEN_TLS 0x1234560L

// Ends with 7 if the thread pointer is the one clone was given, 8 if not; touches no
// thread-local data.
static int thread_pointer_given(void) {
    long now;
    __asm__ volatile("mrs %0, tpidr_el0" : "=r"(now));
    return now == GIVEN_TLS ? 7 : 8;
}

static const char *name(long error) {
    switch (error) {
    case EINVAL: return "EINVAL";
    case EPERM: return "EPERM";
    default: return "other";
    }
}

// Prints what clone answered for `flags`; a child it should not have made ends at once.
static void refused(const char *label, long flags) {
    int pidfd = -1;
    long answer = raw_clone(flags, stack + sizeof stack, &pidfd, 0, end_at_once);
    if (answer < 0) {
        printf("%s: %s\n", label, name(-answer));
    } else {
        printf("%s: made a child\n", label);
        usleep(100000);
        waitpid(answer, 0, __WALL | WNOHANG);
    }
}

static void handler(int signal) { (void)signal; }

static volatile int usr1_count, chld_count;
static void count_usr1(int signal) { (void)signal; usr1_count++; }
static void count_chld(int signal) { (void)signal; chld_count++; }

static void *nothing(void *unused) { return unused; }

static volatile int thread_disabled = -1, thread_tid_word, thread_done;

// Records whether a new thread's alternate signal stack is disabled, as Linux leaves it.
static void *thread_alternate_stack(void *unused) {
    stack_t old;
    sigaltstack(0, &old);
    thread_disabled = (old.ss_flags & SS_DISABLE) != 0;
    return unused;
}

static int thread_ends(void) {
    thread_done = 1;
    return 0;
}

// Records whether its alternate signal stack is disabled, as Linux leaves a process on the
// caller's memory that is not a vfork child.
static int alternate_stack(void) {
    stack_t old;
    sigaltstack(0, &old);
    disabled = (old.ss_flags & SS_DISABLE) != 0;
    return 0;
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    printf("first: %d\n", getpid() == 1);
    refused("CLONE_NEWNS with CLONE_FS", CLONE_NEWNS | CLONE_FS | SIGCHLD);
    refused("CLONE_NEWUSER with CLONE_FS", CLONE_NEWUSER | CLONE_FS | SIGCHLD);
    refused("CLONE_THREAD without CLONE_SIGHAND", CLONE_THREAD | CLONE_VM);
    refused("CLONE_SIGHAND without CLONE_VM", CLONE_SIGHAND | SIGCHLD);
    refused("CLONE_PARENT from the first process", CLONE_PARENT | SIGCHLD);
    refused("CLONE_PIDFD with CLONE_DETACHED", CLONE_PIDFD | CLONE_DETACHED | SIGCHLD);
    refused("CLONE_THREAD with CLONE_NEWUSER",
            CLONE_THREAD | CLONE_SIGHAND | CLONE_VM | CLONE_NEWUSER);
    refused("CLONE_THREAD with CLONE_NEWPID",
            CLONE_THREAD | CLONE_SIGHAND | CLONE_VM | CLONE_NEWPID);
    // Alone, each namespace flag is no reason for EINVAL; a new namespace needs a power the
    // container's root does not have.
    refused("CLONE_NEWNS", CLONE_NEWNS | SIGCHLD);
    refused("CLONE_NEWUTS", CLONE_NEWUTS | SIGCHLD);
    refused("CLONE_NEWIPC", CLONE_NEWIPC | SIGCHLD);
    refused("CLONE_NEWPID without CLONE_THREAD", CLONE_NEWPID | SIGCHLD);
    refused("CLONE_NEWNET", CLONE_NEWNET | SIGCHLD);
    refused("CLONE_NEWCGROUP", CLONE_NEWCGROUP | SIGCHLD);

    // A forked child changes its own handler; this process's stays.
    signal(SIGUSR1, SIG_IGN);
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        signal(SIGUSR1, handler);
        _exit(0);
    }
    waitpid(child, 0, 0);
    struct sigaction now;
    sigaction(SIGUSR1, 0, &now);
    printf("handler after the child set its own: ignored %d\n", now.sa_handler == SIG_IGN);
    signal(SIGUSR1, SIG_DFL);

    // fork returns while its child runs: the child waits for a byte this process writes after.
    int go[2];
    pipe(go);
    fflush(stdout);
    child = fork();
    if (child == 0) {
        struct pollfd ready = {.fd = go[0], .events = POLLIN};
        poll(&ready, 1, 3000);
        _exit(0);
    }
    printf("the child runs when fork returns: %d\n", waitpid(child, 0, WNOHANG) == 0);
    write(go[1], "", 1);
    waitpid(child, 0, 0);
    close(go[0]);
    close(go[1]);

    // A process on this memory, given a child-tid address but not CLONE_CHILD_CLEARTID: the
    // address keeps its value when it ends. It also has no alternate signal stack.
    stack_t given = {.ss_sp = alternate, .ss_size = sizeof alternate, .ss_flags = 0};
    sigaltstack(&given, 0);
    child_tid = 7;
    disabled = -1;
    long sharer = raw_clone(CLONE_VM | SIGCHLD, stack + sizeof stack, 0, &child_tid,
                            alternate_stack);
    waitpid(sharer, 0, 0);
    printf("child tid word after it ended: %d\n", child_tid);
    printf("its alternate stack disabled: %d\n", disabled);

    // A new thread has no alternate stack either.
    pthread_t stacked;
    pthread_create(&stacked, 0, thread_alternate_stack, 0);
    pthread_join(stacked, 0);
    printf("a new thread's alternate stack disabled: %d\n", thread_disabled);

    // A thread given a child-tid address without CLONE_CHILD_CLEARTID leaves it as it was.
    thread_tid_word = 7;
    raw_clone(CLONE_VM | CLONE_SIGHAND | CLONE_THREAD | CLONE_FS | CLONE_FILES | CLONE_SYSVSEM,
              stack + sizeof stack, 0, &thread_tid_word, thread_ends);
    while (!thread_done)
        usleep(1000);
    usleep(100000);
    printf("a thread's child tid word after it ended: %d\n", thread_tid_word);
    stack_t off = {.ss_flags = SS_DISABLE};
    sigaltstack(&off, 0);

    // A thread made without CLONE_PIDFD leaves the descriptor table as it was.
    int before = open("/dev/null", O_RDONLY);
    close(before);
    pthread_t thread;
    pthread_create(&thread, 0, nothing, 0);
    pthread_join(thread, 0);
    int after = open("/dev/null", O_RDONLY);
    printf("the next descriptor is the same after a thread: %d\n", after == before);
    close(after);

    // A child's adjustment with SEM_UNDO is undone when it ends, as it shares no undo list.
    int semaphores = semget(IPC_PRIVATE, 1, 0600);
    semctl(semaphores, 0, SETVAL, 5);
    fflush(stdout);
    child = fork();
    if (child == 0) {
        struct sembuf down = {.sem_num = 0, .sem_op = -1, .sem_flg = SEM_UNDO};
        semop(semaphores, &down, 1);
        _exit(0);
    }
    waitpid(child, 0, 0);
    printf("semaphore after the child ended: %d\n", semctl(semaphores, 0, GETVAL));
    semctl(semaphores, 0, IPC_RMID);

    // A child's end sends the signal clone was given in its low byte, not SIGCHLD, and none for
    // 0; a wait finds such a child only with __WCLONE.
    signal(SIGUSR1, count_usr1);
    signal(SIGCHLD, count_chld);
    const int exit_signals[] = {SIGUSR1, 0};
    for (int i = 0; i < 2; i++) {
        usr1_count = chld_count = 0;
        fflush(stdout);
        long other = raw_clone(exit_signals[i], stack + sizeof stack, 0, 0, end_at_once);
        int status = -1;
        long plain = waitpid(other, &status, 0);
        printf("exit signal %d: a plain wait %s\n", exit_signals[i],
               plain < 0 ? (errno == ECHILD ? "ECHILD" : "other") : "found it");
        long cloned = waitpid(other, &status, __WCLONE);
        printf("exit signal %d: a wait with __WCLONE found it %d, exited %d; SIGUSR1 %d, SIGCHLD %d\n",
               exit_signals[i], cloned == other, WIFEXITED(status) ? WEXITSTATUS(status) : -1,
               usr1_count, chld_count);
    }
    signal(SIGUSR1, SIG_DFL);
    signal(SIGCHLD, SIG_DFL);

    // A process child given a thread pointer starts with it.
    int status = -1;
    fflush(stdout);
    long tls_child = raw_clone_tls(CLONE_SETTLS | SIGCHLD, stack + sizeof stack, GIVEN_TLS,
                                   thread_pointer_given);
    waitpid(tls_child, &status, 0);
    printf("a child given a thread pointer: exited %d\n", WIFEXITED(status) ? WEXITSTATUS(status) : -1);

    // A process child asked to write its own number writes it into its own copy of the word.
    child_tid = 0;
    status = -1;
    fflush(stdout);
    long settid_child = raw_clone(CLONE_CHILD_SETTID | SIGCHLD, stack + sizeof stack, 0, &child_tid,
                                  own_number_written);
    waitpid(settid_child, &status, 0);
    printf("a child asked to write its number: exited %d, the parent's word %d\n",
           WIFEXITED(status) ? WEXITSTATUS(status) : -1, child_tid);

    // A parent-tid address without CLONE_PARENT_SETTID is left as it was.
    int parent_word = 7;
    status = -1;
    fflush(stdout);
    long plain_child = raw_clone(SIGCHLD, stack + sizeof stack, &parent_word, 0, end_at_once);
    waitpid(plain_child, &status, 0);
    printf("a parent-tid word without its flag: %d\n", parent_word);

    // A parent with SCHED_RESET_ON_FORK: its fork child's policy is the same without the flag.
    struct sched_param none = {0};
    long set = syscall(SYS_sched_setscheduler, 0, SCHED_BATCH | SCHED_RESET_ON_FORK, &none);
    int policy_pipe[2];
    pipe(policy_pipe);
    fflush(stdout);
    pid_t scheduled = fork();
    if (scheduled == 0) {
        int policy = (int)syscall(SYS_sched_getscheduler, 0);
        write(policy_pipe[1], &policy, sizeof policy);
        _exit(0);
    }
    int child_policy = -1;
    read(policy_pipe[0], &child_policy, sizeof child_policy);
    waitpid(scheduled, 0, 0);
    printf("SCHED_RESET_ON_FORK: set %ld, the parent's policy %lx, its child's %x\n", set,
           syscall(SYS_sched_getscheduler, 0), child_policy);
    syscall(SYS_sched_setscheduler, 0, SCHED_OTHER, &none);
    close(policy_pipe[0]);
    close(policy_pipe[1]);

    // A wait for a process group: the caller's own first, then another's. The child in the other
    // group is made first, so a wait for any child would find it first.
    int group_ready[2];
    pipe(group_ready);
    fflush(stdout);
    pid_t in_other = fork();
    if (in_other == 0) {
        setpgid(0, 0);
        write(group_ready[1], "", 1);
        _exit(2);
    }
    setpgid(in_other, in_other);
    char ready_byte;
    read(group_ready[0], &ready_byte, 1);
    pid_t in_own = fork();
    if (in_own == 0)
        _exit(1);
    usleep(100000);
    status = -1;
    pid_t from_own = waitpid(0, &status, 0);
    printf("a wait for its own group: its child %d, exited %d\n", from_own == in_own,
           WIFEXITED(status) ? WEXITSTATUS(status) : -1);
    status = -1;
    pid_t from_group = waitpid(-in_other, &status, 0);
    printf("a wait for the other group: its child %d, exited %d\n", from_group == in_other,
           WIFEXITED(status) ? WEXITSTATUS(status) : -1);
    close(group_ready[0]);
    close(group_ready[1]);

    // CLONE_PARENT from a child: the new process is this process's child, and its end sends the
    // caller's own exit signal, SIGCHLD, whatever clone was given. The caller stays until this
    // process has reaped the new one, so only that end is counted.
    int pipe_fds[2], released[2];
    pipe(pipe_fds);
    pipe(released);
    signal(SIGUSR1, count_usr1);
    signal(SIGCHLD, count_chld);
    usr1_count = chld_count = 0;
    fflush(stdout);
    pid_t middle = fork();
    if (middle == 0) {
        long sibling = raw_clone(CLONE_PARENT | SIGUSR1, stack + sizeof stack, 0, 0, end_at_once);
        write(pipe_fds[1], &sibling, sizeof sibling);
        char byte;
        read(released[0], &byte, 1);
        _exit(0);
    }
    long sibling = -1;
    read(pipe_fds[0], &sibling, sizeof sibling);
    status = -1;
    long found = waitpid(sibling, &status, 0);
    printf("CLONE_PARENT from a child: this process waits for it %d, exited %d; SIGUSR1 %d, "
           "SIGCHLD %d\n",
           found == sibling, WIFEXITED(status) ? WEXITSTATUS(status) : -1, usr1_count,
           chld_count);
    write(released[1], "", 1);
    waitpid(middle, 0, 0);
    close(pipe_fds[0]);
    close(pipe_fds[1]);
    close(released[0]);
    close(released[1]);
    signal(SIGUSR1, SIG_DFL);
    signal(SIGCHLD, SIG_DFL);
    return 0;
}
