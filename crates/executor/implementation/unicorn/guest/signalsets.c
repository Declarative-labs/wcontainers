// The signal sets Linux fixes: SIGKILL and SIGSTOP stay out of every mask (sigprocmask, an
// action's mask, the mask while its handler runs, rt_sigsuspend's); a stop signal drops a pending
// SIGCONT and SIGCONT drops every pending stop signal, SIGSTOP sent to a stopped process too; the
// signals a fault raises are taken first, lowest number first, then the others; a standard signal
// is queued once, a real-time one as often as it is sent; SIG_IGN drops a pending signal; and
// SA_RESETHAND resets its own action only.
#define _GNU_SOURCE
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include <sys/wait.h>
#include <unistd.h>

// The first word of the kernel's signal set: bit n-1 for signal n.
static unsigned long word(const sigset_t *set) {
    unsigned long first;
    memcpy(&first, set, sizeof first);
    return first;
}

static unsigned long current_mask(void) {
    sigset_t now;
    sigprocmask(SIG_BLOCK, 0, &now);
    return word(&now);
}

static unsigned long pending_now(void) {
    sigset_t pending;
    sigpending(&pending);
    return word(&pending);
}

static volatile unsigned long mask_in_handler;
static void record_mask(int signal) {
    (void)signal;
    mask_in_handler = current_mask();
}

static volatile int order[16], taken;
static void record_order(int signal) { order[taken++] = signal; }

static void masks(void) {
    sigset_t full;
    sigfillset(&full);
    sigprocmask(SIG_SETMASK, &full, 0);
    printf("sigprocmask of every signal: %lx\n", current_mask());
    sigset_t none;
    sigemptyset(&none);
    sigprocmask(SIG_SETMASK, &none, 0);

    struct sigaction action = {0}, back;
    action.sa_handler = record_mask;
    sigfillset(&action.sa_mask);
    sigaction(SIGUSR1, &action, 0);
    sigaction(SIGUSR1, 0, &back);
    printf("an action's mask of every signal: %lx\n", word(&back.sa_mask));
    raise(SIGUSR1);
    printf("the mask while its handler runs: %lx\n", mask_in_handler);

    // rt_sigsuspend with every signal but SIGALRM: the handler sees the mask it set.
    struct sigaction alarm_action = {0};
    alarm_action.sa_handler = record_mask;
    sigaction(SIGALRM, &alarm_action, 0);
    sigset_t all_but_alarm;
    sigfillset(&all_but_alarm);
    sigdelset(&all_but_alarm, SIGALRM);
    struct itimerval soon = {{0, 0}, {0, 50000}};
    sigset_t alarm_only;
    sigemptyset(&alarm_only);
    sigaddset(&alarm_only, SIGALRM);
    sigprocmask(SIG_BLOCK, &alarm_only, 0);
    setitimer(ITIMER_REAL, &soon, 0);
    sigsuspend(&all_but_alarm);
    printf("the mask while sigsuspend's handler runs: %lx\n", mask_in_handler);
    sigprocmask(SIG_SETMASK, &none, 0);
    signal(SIGUSR1, SIG_DFL);
    signal(SIGALRM, SIG_DFL);
}

static void stops_and_continues(void) {
    static const int stops[] = {SIGTSTP, SIGTTIN, SIGTTOU};
    sigset_t blocked;
    sigemptyset(&blocked);
    sigaddset(&blocked, SIGCONT);
    for (int i = 0; i < 3; i++)
        sigaddset(&blocked, stops[i]);
    sigprocmask(SIG_BLOCK, &blocked, 0);
    for (int i = 0; i < 3; i++) {
        kill(getpid(), SIGCONT);
        unsigned long before = pending_now();
        kill(getpid(), stops[i]);
        unsigned long after = pending_now();
        printf("signal %d: pending before %lx, after %lx\n", stops[i], before, after);
        kill(getpid(), SIGCONT);
        printf("then SIGCONT: pending %lx\n", pending_now());
        sigset_t taken_back;
        sigemptyset(&taken_back);
        sigaddset(&taken_back, SIGCONT);
        struct timespec now = {0, 0};
        sigtimedwait(&taken_back, 0, &now);
    }
    sigprocmask(SIG_UNBLOCK, &blocked, 0);

    // SIGSTOP sent to a stopped child stays pending until SIGCONT drops it.
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        for (;;)
            pause();
    }
    int status = 0;
    kill(child, SIGSTOP);
    waitpid(child, &status, WUNTRACED);
    printf("child: stopped %d\n", WIFSTOPPED(status) ? WSTOPSIG(status) : -1);
    kill(child, SIGSTOP);
    usleep(100000);
    kill(child, SIGCONT);
    waitpid(child, &status, WCONTINUED);
    printf("child: continued %d\n", WIFCONTINUED(status));
    usleep(200000);
    pid_t again = waitpid(child, &status, WUNTRACED | WNOHANG);
    printf("child: stopped again after SIGCONT %d\n", again == child);
    kill(child, SIGKILL);
    waitpid(child, &status, 0);
}

static void fault_signals_first(void) {
    static const int signals[] = {SIGHUP, SIGINT, SIGUSR1, SIGSYS, SIGSEGV, SIGFPE, SIGBUS, SIGTRAP,
                                  SIGILL};
    const int count = sizeof signals / sizeof signals[0];
    sigset_t full, none;
    sigfillset(&full);
    sigemptyset(&none);
    sigprocmask(SIG_SETMASK, &full, 0);
    for (int i = 0; i < count; i++) {
        struct sigaction action = {0};
        action.sa_handler = record_order;
        sigfillset(&action.sa_mask);
        sigaction(signals[i], &action, 0);
        kill(getpid(), signals[i]);
    }
    taken = 0;
    sigprocmask(SIG_SETMASK, &none, 0);
    printf("taken in order:");
    for (int i = 0; i < taken; i++)
        printf(" %d", order[i]);
    printf("\n");
    for (int i = 0; i < count; i++)
        signal(signals[i], SIG_DFL);
}

// The kernel's sigaction, for signals the C library keeps for itself (32 to 34).
struct kernel_sigaction {
    void (*handler)(int);
    unsigned long flags;
    void (*restorer)(void);
    unsigned long mask;
};

static volatile int counts[65];
static void count_each(int signal) { counts[signal]++; }

// A standard signal sent twice while blocked arrives once; a real-time one, the lowest (32) and
// the highest (64) too, arrives as often as it was sent.
static void queued(void) {
    static const int signals[] = {SIGUSR1, 32, 64};
    unsigned long blocked = 0;
    for (int i = 0; i < 3; i++) {
        struct kernel_sigaction action = {count_each, 0, 0, 0};
        syscall(SYS_rt_sigaction, signals[i], &action, 0, 8);
        blocked |= 1UL << (signals[i] - 1);
    }
    syscall(SYS_rt_sigprocmask, SIG_BLOCK, &blocked, 0, 8);
    for (int i = 0; i < 3; i++) {
        syscall(SYS_kill, getpid(), signals[i]);
        syscall(SYS_kill, getpid(), signals[i]);
    }
    syscall(SYS_rt_sigprocmask, SIG_UNBLOCK, &blocked, 0, 8);
    for (int i = 0; i < 3; i++) {
        printf("signal %d sent twice while blocked: taken %d\n", signals[i], counts[signals[i]]);
        struct kernel_sigaction reset = {SIG_DFL, 0, 0, 0};
        syscall(SYS_rt_sigaction, signals[i], &reset, 0, 8);
    }
}

// Setting SIG_IGN drops a pending signal, standard or real-time; setting a handler does not.
static void ignored_drops_pending(void) {
    static const int signals[] = {SIGUSR2, 40};
    for (int i = 0; i < 2; i++) {
        unsigned long blocked = 1UL << (signals[i] - 1);
        struct kernel_sigaction handled = {count_each, 0, 0, 0};
        syscall(SYS_rt_sigaction, signals[i], &handled, 0, 8);
        syscall(SYS_rt_sigprocmask, SIG_BLOCK, &blocked, 0, 8);
        syscall(SYS_kill, getpid(), signals[i]);
        syscall(SYS_rt_sigaction, signals[i], &handled, 0, 8);
        int kept = (pending_now() & blocked) != 0;
        struct kernel_sigaction ignored = {SIG_IGN, 0, 0, 0};
        syscall(SYS_rt_sigaction, signals[i], &ignored, 0, 8);
        int after_ignore = (pending_now() & blocked) != 0;
        syscall(SYS_rt_sigaction, signals[i], &handled, 0, 8);
        syscall(SYS_rt_sigprocmask, SIG_UNBLOCK, &blocked, 0, 8);
        printf("signal %d pending: with a new handler %d, once ignored %d; taken %d\n", signals[i],
               kept, after_ignore, counts[signals[i]]);
        struct kernel_sigaction reset = {SIG_DFL, 0, 0, 0};
        syscall(SYS_rt_sigaction, signals[i], &reset, 0, 8);
    }
}

// SA_RESETHAND: the action goes back to the default once its handler is called; another
// signal's action stays.
static void reset_once(void) {
    struct sigaction once = {0}, other = {0}, now;
    once.sa_handler = record_mask;
    once.sa_flags = SA_RESETHAND;
    other.sa_handler = record_mask;
    sigaction(SIGUSR1, &once, 0);
    sigaction(SIGUSR2, &other, 0);
    sigaction(SIGPWR, &other, 0);
    raise(SIGUSR1);
    sigaction(SIGUSR1, 0, &now);
    int usr1_default = now.sa_handler == SIG_DFL;
    sigaction(SIGUSR2, 0, &now);
    int usr2_kept = now.sa_handler == record_mask;
    sigaction(SIGPWR, 0, &now);
    int pwr_kept = now.sa_handler == record_mask;
    printf("SA_RESETHAND: SIGUSR1 default %d, SIGUSR2 kept %d, SIGPWR kept %d\n", usr1_default,
           usr2_kept, pwr_kept);
    signal(SIGUSR2, SIG_DFL);
    signal(SIGPWR, SIG_DFL);
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    masks();
    reset_once();
    ignored_drops_pending();
    stops_and_continues();
    fault_signals_first();
    queued();
    return 0;
}
