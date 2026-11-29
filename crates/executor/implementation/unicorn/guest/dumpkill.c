// A core dump in the working directory: a child with a second thread aborts, dumping core.
// Prints how the child ended.
#define _GNU_SOURCE
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

static void *sleeper(void *unused) {
    for (;;)
        pause();
    return unused;
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    struct rlimit unlimited = {RLIM_INFINITY, RLIM_INFINITY};
    setrlimit(RLIMIT_CORE, &unlimited);
    unlink("core");
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        pthread_t thread;
        pthread_create(&thread, 0, sleeper, 0);
        usleep(50000);
        abort();
    }
    int status = 0;
    waitpid(child, &status, 0);
    printf("child: signalled %d signal %d core %d\n", WIFSIGNALED(status),
           WIFSIGNALED(status) ? WTERMSIG(status) : -1, WCOREDUMP(status) ? 1 : 0);
    unlink("core");
    return 0;
}
