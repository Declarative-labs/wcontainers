// The container's first process, which Linux keeps from the signals it has no handler for: a
// SIGTERM it blocked when its child sent it is dropped once it unblocks it, but a fault it takes
// itself still ends it (`force_sig_info` lets that through).
#define _GNU_SOURCE
#include <signal.h>
#include <stdio.h>
#include <sys/wait.h>
#include <unistd.h>

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    printf("first: %d\n", getpid() == 1);
    sigset_t set;
    sigemptyset(&set);
    sigaddset(&set, SIGTERM);
    sigprocmask(SIG_BLOCK, &set, 0);
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        kill(getppid(), SIGTERM);
        _exit(0);
    }
    waitpid(child, 0, 0);
    sigset_t pending;
    sigpending(&pending);
    printf("SIGTERM pending while blocked: %d\n", sigismember(&pending, SIGTERM));
    sigprocmask(SIG_UNBLOCK, &set, 0);
    sigpending(&pending);
    printf("lived past unblocking it, pending %d\n", sigismember(&pending, SIGTERM));
    fflush(stdout);
    *(volatile int *)0 = 1;
    printf("lived past a fault\n");
    return 0;
}
