// A child in sigsuspend that is stopped and continued runs sigsuspend again with no handler run in
// between, so the mask it had before is put back first: once a handled signal ends the call, the
// signal it blocked before is blocked again.
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

static void handler(int signal) { (void)signal; }

// Waits until `pid` sleeps in a call (its /proc state is S).
static void wait_sleeping(pid_t pid) {
    char path[64], line[512];
    snprintf(path, sizeof path, "/proc/%d/stat", pid);
    for (int tries = 0; tries < 500; tries++) {
        FILE *file = fopen(path, "r");
        char state = 0;
        if (file && fgets(line, sizeof line, file)) {
            char *end = strrchr(line, ')');
            if (end && end[1] == ' ')
                state = end[2];
        }
        if (file)
            fclose(file);
        if (state == 'S')
            return;
        usleep(10000);
    }
}

int main(void) {
    setvbuf(stdout, NULL, _IONBF, 0);
    int said[2];
    pipe(said);
    pid_t child = fork();
    if (child == 0) {
        close(said[0]);
        sigset_t blocked, none, now;
        sigemptyset(&blocked);
        sigaddset(&blocked, SIGUSR1);
        sigprocmask(SIG_BLOCK, &blocked, 0);
        signal(SIGUSR1, handler);
        write(said[1], "", 1);
        sigemptyset(&none);
        int answer = sigsuspend(&none);
        sigprocmask(SIG_BLOCK, 0, &now);
        dprintf(said[1], "child: sigsuspend %d, SIGUSR1 blocked again %d\n", answer,
                sigismember(&now, SIGUSR1));
        _exit(0);
    }
    close(said[1]);
    char byte;
    read(said[0], &byte, 1);
    wait_sleeping(child);
    int status = 0;
    kill(child, SIGSTOP);
    waitpid(child, &status, WUNTRACED);
    printf("stopped %d\n", WIFSTOPPED(status));
    kill(child, SIGCONT);
    waitpid(child, &status, WCONTINUED);
    printf("continued %d\n", WIFCONTINUED(status));
    wait_sleeping(child);
    kill(child, SIGUSR1);
    waitpid(child, &status, 0);
    char text[128];
    ssize_t length = read(said[0], text, sizeof text - 1);
    text[length > 0 ? length : 0] = 0;
    fputs(text, stdout);
    return 0;
}
