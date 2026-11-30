// Signals sent to a stopped process whose threads spin in their own code are not acted on until the
// process continues: SIGUSR2, then SIGUSR1, sent while it is stopped; neither handler has run
// 200 ms later, and both run once SIGCONT comes. With one thread the order they run in shows when
// they were taken: Linux takes the lower-numbered first and runs the last frame it wrote first, so
// SIGUSR2's handler runs first; one taken as it was sent would run SIGUSR1's first. With two
// threads only how many ran is printed, as each thread may take one.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <sys/wait.h>
#include <unistd.h>

static int report[2];

static void on_signal(int signal) {
    write(report[1], signal == SIGUSR1 ? "1" : "2", 1);
}

static void *spin(void *unused) {
    (void)unused;
    for (volatile unsigned long i = 0;; i++) {
    }
    return 0;
}

static void run(const char *label, int threads) {
    fflush(stdout);
    pipe2(report, O_NONBLOCK);
    int ready[2];
    pipe(ready);
    pid_t child = fork();
    if (child == 0) {
        signal(SIGUSR1, on_signal);
        signal(SIGUSR2, on_signal);
        pthread_t thread;
        for (int i = 1; i < threads; i++)
            pthread_create(&thread, 0, spin, 0);
        write(ready[1], "r", 1);
        spin(0);
    }
    char byte;
    read(ready[0], &byte, 1);
    kill(child, SIGSTOP);
    int status = 0;
    waitpid(child, &status, WUNTRACED);
    printf("%s: stopped %d\n", label, WIFSTOPPED(status));
    kill(child, SIGUSR2);
    kill(child, SIGUSR1);
    usleep(200000);
    char seen[8] = "";
    long got = read(report[0], seen, sizeof seen);
    printf("%s: handlers run while stopped %ld\n", label, got < 0 ? 0 : got);
    kill(child, SIGCONT);
    int flags = fcntl(report[0], F_GETFL);
    fcntl(report[0], F_SETFL, flags & ~O_NONBLOCK);
    got = 0;
    while (got < 2) {
        long more = read(report[0], seen + got, 2 - got);
        if (more <= 0)
            break;
        got += more;
    }
    if (threads == 1)
        printf("%s: after SIGCONT %.2s\n", label, seen);
    else
        printf("%s: after SIGCONT %ld ran\n", label, got);
    kill(child, SIGKILL);
    waitpid(child, &status, 0);
    close(report[0]);
    close(report[1]);
    close(ready[0]);
    close(ready[1]);
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    run("one thread", 1);
    run("two threads", 2);
    return 0;
}
