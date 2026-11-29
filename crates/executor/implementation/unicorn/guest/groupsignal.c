// A terminal's interrupt key signals its foreground process group alone: not the session leader
// in another group, nor a process outside the session.
#define _GNU_SOURCE
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/ioctl.h>
#include <sys/wait.h>
#include <termios.h>
#include <unistd.h>

static volatile int interrupts;
static void count(int signal) {
    (void)signal;
    interrupts++;
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    signal(SIGINT, count);
    int master = posix_openpt(O_RDWR | O_NOCTTY);
    grantpt(master);
    unlockpt(master);
    char *name = ptsname(master);
    int ready[2], report[2];
    pipe(ready);
    pipe(report);
    fflush(stdout);
    pid_t leader = fork();
    if (leader == 0) {
        setsid();
        int slave = open(name, O_RDWR);
        ioctl(slave, TIOCSCTTY, 0);
        pid_t foreground = fork();
        if (foreground == 0) {
            setpgid(0, 0);
            for (int tries = 0; tries < 300 && tcgetpgrp(slave) != getpid(); tries++)
                usleep(10000);
            write(ready[1], "r", 1);
            for (int tries = 0; tries < 300 && interrupts == 0; tries++)
                usleep(10000);
            usleep(100000);
            dprintf(report[1], "foreground group: interrupts %d\n", interrupts);
            _exit(0);
        }
        setpgid(foreground, foreground);
        signal(SIGTTOU, SIG_IGN);
        tcsetpgrp(slave, foreground);
        waitpid(foreground, 0, 0);
        dprintf(report[1], "session leader: interrupts %d\n", interrupts);
        _exit(0);
    }
    char byte;
    read(ready[0], &byte, 1);
    write(master, "\x03", 1);
    waitpid(leader, 0, 0);
    close(report[1]);
    char text[256];
    ssize_t length;
    while ((length = read(report[0], text, sizeof text - 1)) > 0) {
        text[length] = 0;
        printf("%s", text);
    }
    printf("outside the session: interrupts %d\n", interrupts);
    return 0;
}
