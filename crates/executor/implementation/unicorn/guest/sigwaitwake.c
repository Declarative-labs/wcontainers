// A child waiting in sigwaitinfo (no time limit) for a signal it blocks is woken by that signal when
// it comes; another blocked signal leaves it waiting. A child still waiting three seconds after
// the signal is killed and said to be.
#define _GNU_SOURCE
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

// The state /proc gives for `pid`: S while it sleeps in a call.
static char state(pid_t pid) {
    char path[64], line[512];
    snprintf(path, sizeof path, "/proc/%d/stat", pid);
    FILE *file = fopen(path, "r");
    char found = 0;
    if (file && fgets(line, sizeof line, file)) {
        char *end = strrchr(line, ')');
        if (end && end[1] == ' ')
            found = end[2];
    }
    if (file)
        fclose(file);
    return found;
}

static void wait_sleeping(pid_t pid) {
    for (int tries = 0; tries < 500 && state(pid) != 'S'; tries++)
        usleep(10000);
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    int said[2];
    pipe(said);
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        close(said[0]);
        sigset_t blocked, waited;
        sigemptyset(&blocked);
        sigaddset(&blocked, SIGUSR1);
        sigaddset(&blocked, SIGUSR2);
        sigprocmask(SIG_BLOCK, &blocked, 0);
        sigemptyset(&waited);
        sigaddset(&waited, SIGUSR1);
        write(said[1], "", 1);
        siginfo_t info;
        memset(&info, 0, sizeof info);
        int got = sigwaitinfo(&waited, &info);
        dprintf(said[1], "child: sigwaitinfo %d, from its parent %d\n", got,
                info.si_pid == getppid());
        _exit(0);
    }
    close(said[1]);
    char byte;
    read(said[0], &byte, 1);
    wait_sleeping(child);
    kill(child, SIGUSR2);
    usleep(100000);
    printf("still waiting after SIGUSR2: %d\n", state(child) == 'S');
    kill(child, SIGUSR1);
    pid_t ended = 0;
    for (int tries = 0; tries < 300 && ended == 0; tries++) {
        ended = waitpid(child, 0, WNOHANG);
        if (ended == 0)
            usleep(10000);
    }
    if (ended == 0) {
        printf("the child still waited\n");
        kill(child, SIGKILL);
        waitpid(child, 0, 0);
    }
    char text[128];
    ssize_t length = read(said[0], text, sizeof text - 1);
    text[length > 0 ? length : 0] = 0;
    fputs(text, stdout);
    return 0;
}
