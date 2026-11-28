// A child spinning in its own code (making no call) that is sent SIGSTOP acts on it before it runs
// any more of its code: on one CPU the counter it moves, in memory both share, is where the
// sender's kill left it once the child is stopped.
#include <signal.h>
#include <stdio.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <unistd.h>

int main(void) {
    setvbuf(stdout, NULL, _IONBF, 0);
    volatile unsigned long *counter =
        mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANONYMOUS, -1, 0);
    pid_t child = fork();
    if (child == 0) {
        for (;;)
            (*counter)++;
    }
    // Lets the child spin.
    usleep(100000);
    kill(child, SIGSTOP);
    unsigned long sent = *counter;
    int status = 0;
    waitpid(child, &status, WUNTRACED);
    unsigned long stopped = *counter;
    printf("stopped %d, spun before %d, ran after SIGSTOP %d\n", WIFSTOPPED(status), sent > 0,
           stopped != sent);
    kill(child, SIGKILL);
    waitpid(child, &status, 0);
    return 0;
}
