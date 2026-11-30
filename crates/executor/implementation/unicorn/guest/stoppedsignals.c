// A signal sent to a stopped process whose threads spin in their own code is not acted on until the
// process continues: with one thread and with two, the handler has not run 200 ms after the signal
// was sent, and runs once SIGCONT comes.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <sys/wait.h>
#include <unistd.h>

static int report[2];

static void on_usr1(int signal) {
    (void)signal;
    write(report[1], "h", 1);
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
        signal(SIGUSR1, on_usr1);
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
    kill(child, SIGUSR1);
    usleep(200000);
    char seen[8];
    long got = read(report[0], seen, sizeof seen);
    printf("%s: handler ran while stopped %ld\n", label, got < 0 ? 0 : got);
    kill(child, SIGCONT);
    int fd_flags = fcntl(report[0], F_GETFL);
    fcntl(report[0], F_SETFL, fd_flags & ~O_NONBLOCK);
    got = read(report[0], seen, 1);
    printf("%s: after SIGCONT %ld\n", label, got);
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
