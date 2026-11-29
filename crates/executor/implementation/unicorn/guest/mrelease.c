// process_mrelease on a child as it lives, as a SIGKILL ends it, once it has ended and once it is
// reaped.
#define _GNU_SOURCE
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

#ifndef SYS_process_mrelease
#define SYS_process_mrelease 448
#endif

static void release(const char *when, int pidfd) {
    errno = 0;
    long answer = syscall(SYS_process_mrelease, pidfd, 0);
    printf("%s: %ld %s\n", when, answer, answer < 0 ? strerror(errno) : "");
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        for (;;)
            pause();
    }
    int pidfd = syscall(SYS_pidfd_open, child, 0);
    release("living", pidfd);
    kill(child, SIGKILL);
    release("just sent SIGKILL", pidfd);
    siginfo_t info;
    waitid(P_PID, child, &info, WEXITED | WNOWAIT);
    release("ended, not reaped", pidfd);
    waitpid(child, 0, 0);
    release("reaped", pidfd);
    close(pidfd);
    return 0;
}
