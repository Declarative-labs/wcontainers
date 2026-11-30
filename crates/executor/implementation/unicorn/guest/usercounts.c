// What a user's counts allow, as a user drawn at random from a billion (the reference counts a
// user's pipes and signals across the whole host, so two runs at once as one user would change
// each other's answers): pipes made past the soft limit on pipe pages (pipe-user-pages-soft) are
// small and may not grow unless the caller has CAP_SYS_RESOURCE or CAP_SYS_ADMIN in effect; and
// queued real-time signals and POSIX timers stop at the RLIMIT_SIGPENDING the user's queued
// signals count against, past which kill's real-time signal loses its information. The harness
// runs it with one power added or none; the program keeps its powers across the change of user.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <linux/capability.h>
#include <signal.h>
#include <stdio.h>
#include <sys/prctl.h>
#include <sys/random.h>
#include <sys/resource.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>

#define PIPES 1100

static void keep_effective(void) {
    struct __user_cap_header_struct header = {_LINUX_CAPABILITY_VERSION_3, 0};
    struct __user_cap_data_struct data[2] = {{0}};
    syscall(SYS_capget, &header, data);
    data[0].effective = data[0].permitted;
    data[1].effective = data[1].permitted;
    syscall(SYS_capset, &header, data);
}

static int fds[PIPES][2];

static volatile int sender_of[65], code_of[65];
static void record_sender(int signal, siginfo_t *info, void *context) {
    (void)context;
    sender_of[signal] = info->si_pid;
    code_of[signal] = info->si_code;
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    struct rlimit pending = {3, 3};
    setrlimit(RLIMIT_SIGPENDING, &pending);
    unsigned int drawn = 0;
    if (getrandom(&drawn, sizeof drawn, 0) != sizeof drawn) {
        printf("no random number\n");
        return 1;
    }
    uid_t user = 100000 + drawn % 1000000000;
    if (prctl(PR_SET_KEEPCAPS, 1) || setresuid(user, user, user)) {
        printf("could not change user\n");
        return 1;
    }
    keep_effective();

    int made = 0;
    while (made < PIPES && pipe(fds[made]) == 0)
        made++;
    printf("pipes made: %d\n", made);
    printf("the first pipe's size: %d\n", fcntl(fds[0][0], F_GETPIPE_SZ));
    printf("the last pipe's size: %d\n", fcntl(fds[made - 1][0], F_GETPIPE_SZ));
    int grown = fcntl(fds[made - 1][0], F_SETPIPE_SZ, 65536);
    printf("the last pipe grown to 65536: %d %s\n", grown, grown < 0 && errno == EPERM ? "EPERM" : "");
    for (int i = 0; i < made; i++) {
        close(fds[i][0]);
        close(fds[i][1]);
    }

    // Real-time signals queued with information of their own, blocked, until the count is full.
    sigset_t real_time;
    sigemptyset(&real_time);
    sigaddset(&real_time, SIGRTMIN + 1);
    sigprocmask(SIG_BLOCK, &real_time, 0);
    union sigval value = {.sival_int = 7};
    int queued = 0;
    while (queued < 10 && sigqueue(getpid(), SIGRTMIN + 1, value) == 0)
        queued++;
    printf("signals queued under a limit of 3: %d, then %s\n", queued,
           errno == EAGAIN ? "EAGAIN" : "other");
    // The count full: kill's SIGRTMIN comes without its information, a standard signal with it.
    struct kernel_sigaction {
        void (*handler)(int, siginfo_t *, void *);
        unsigned long flags;
        void (*restorer)(void);
        unsigned long mask;
    } with_info = {record_sender, SA_SIGINFO, 0, 0};
    syscall(SYS_rt_sigaction, 32, &with_info, 0, 8);
    syscall(SYS_rt_sigaction, SIGUSR1, &with_info, 0, 8);
    unsigned long both = (1UL << 31) | (1UL << (SIGUSR1 - 1));
    syscall(SYS_rt_sigprocmask, SIG_BLOCK, &both, 0, 8);
    syscall(SYS_kill, getpid(), 32);
    syscall(SYS_kill, getpid(), SIGUSR1);
    syscall(SYS_rt_sigprocmask, SIG_UNBLOCK, &both, 0, 8);
    printf("with the count full: signal 32 from me %d code %d, SIGUSR1 from me %d code %d\n",
           sender_of[32] == getpid(), code_of[32], sender_of[SIGUSR1] == getpid(),
           code_of[SIGUSR1]);
    struct timespec none = {0, 0};
    while (sigtimedwait(&real_time, 0, &none) > 0)
        ;

    struct sigevent event = {0};
    event.sigev_notify = SIGEV_SIGNAL;
    event.sigev_signo = SIGRTMIN;
    int timers = 0;
    timer_t timer;
    while (timers < 10 && syscall(SYS_timer_create, CLOCK_MONOTONIC, &event, &timer) == 0)
        timers++;
    printf("timers made under a limit of 3 queued signals: %d, then %s\n", timers,
           errno == EAGAIN ? "EAGAIN" : "other");
    return 0;
}
