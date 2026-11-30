// A signal pending twice, once for the thread and once for the process, both blocked: sigsuspend
// with neither blocked returns at once, as the signal is pending, and the handler runs for each.
#define _GNU_SOURCE
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <sys/syscall.h>
#include <unistd.h>

static volatile int handled;

static void on_usr1(int signal) {
    (void)signal;
    handled++;
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    signal(SIGUSR1, on_usr1);
    sigset_t usr1, empty, pending;
    sigemptyset(&usr1);
    sigaddset(&usr1, SIGUSR1);
    sigemptyset(&empty);
    sigprocmask(SIG_BLOCK, &usr1, 0);
    syscall(SYS_tgkill, getpid(), syscall(SYS_gettid), SIGUSR1);
    kill(getpid(), SIGUSR1);
    sigpending(&pending);
    printf("pending %d\n", sigismember(&pending, SIGUSR1));
    errno = 0;
    int answer = sigsuspend(&empty);
    printf("sigsuspend %d EINTR %d, the handler ran %d times\n", answer, errno == EINTR, handled);
    return 0;
}
