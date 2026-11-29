// What an I/O signal carries and when it comes: none once O_ASYNC is cleared or the owner is set
// to 0; a chosen signal that has codes of its own carries SI_SIGIO, any other the poll code; and
// the band of each poll code: data in, room out, a lease broken (POLL_MSG), urgent data
// (POLL_PRI), an error (POLL_ERR) and a peer gone (POLL_HUP).
#define _GNU_SOURCE
#include <arpa/inet.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/wait.h>
#include <unistd.h>

static volatile int count, last_signal, last_code, last_fd;
static volatile long last_band;

static void record(int signal, siginfo_t *info, void *context) {
    (void)context;
    count++;
    last_signal = signal;
    last_code = info->si_code;
    last_band = info->si_band;
    last_fd = info->si_fd;
}

static void on(int signal) {
    struct sigaction action = {0};
    action.sa_sigaction = record;
    action.sa_flags = SA_SIGINFO | SA_RESTART;
    sigaction(signal, &action, 0);
}

static void arm(int fd, int signal) {
    fcntl(fd, F_SETOWN, getpid());
    fcntl(fd, F_SETSIG, signal);
    fcntl(fd, F_SETFL, fcntl(fd, F_GETFL) | O_ASYNC | O_NONBLOCK);
}

static void report(const char *what, int fd) {
    printf("%s: count %d signal %d code %d band %lx fd is it %d\n", what, count, last_signal,
           last_code, last_band, last_fd == fd);
    count = last_signal = last_code = 0;
    last_band = 0;
    last_fd = -1;
}

static void guard(void) {
    int fds[2];
    pipe(fds);
    on(SIGIO);
    arm(fds[0], 0);
    write(fds[1], "a", 1);
    report("armed, a write", fds[0]);
    fcntl(fds[0], F_SETFL, O_NONBLOCK);
    write(fds[1], "b", 1);
    report("O_ASYNC cleared, a write", fds[0]);
    fcntl(fds[0], F_SETFL, O_NONBLOCK | O_ASYNC);
    fcntl(fds[0], F_SETOWN, 0);
    write(fds[1], "c", 1);
    report("owner 0, a write", fds[0]);
    close(fds[0]);
    close(fds[1]);
    signal(SIGIO, SIG_DFL);
}

static void codes(void) {
    const int chosen[] = {SIGUSR1, SIGRTMIN + 2, SIGILL, SIGFPE, SIGSEGV, SIGBUS, SIGTRAP,
                                 SIGCHLD, SIGSYS};
    for (unsigned i = 0; i < sizeof chosen / sizeof chosen[0]; i++) {
        int fds[2];
        pipe(fds);
        on(chosen[i]);
        arm(fds[0], chosen[i]);
        write(fds[1], "a", 1);
        char label[48];
        snprintf(label, sizeof label, "signal %d chosen, a write", chosen[i]);
        report(label, fds[0]);
        // The writer's room: its reader takes the byte.
        arm(fds[1], chosen[i]);
        char byte;
        read(fds[0], &byte, 1);
        snprintf(label, sizeof label, "signal %d chosen, room", chosen[i]);
        report(label, fds[1]);
        close(fds[0]);
        close(fds[1]);
        signal(chosen[i], SIG_DFL);
    }
}

static void lease_broken(void) {
    int fd = open("/tmp/leased", O_CREAT | O_TRUNC | O_RDONLY, 0644);
    on(SIGUSR2);
    fcntl(fd, F_SETOWN, getpid());
    fcntl(fd, F_SETSIG, SIGUSR2);
    int leased = fcntl(fd, F_SETLEASE, F_RDLCK);
    count = last_signal = last_code = 0;
    last_band = 0;
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        int writer = open("/tmp/leased", O_WRONLY | O_NONBLOCK);
        _exit(writer < 0 ? 1 : 0);
    }
    for (int tries = 0; tries < 300 && last_signal != SIGUSR2; tries++)
        usleep(10000);
    printf("lease taken %d; ", leased == 0);
    report("a writer opened the file", fd);
    fcntl(fd, F_SETLEASE, F_UNLCK);
    waitpid(child, 0, 0);
    close(fd);
    unlink("/tmp/leased");
    signal(SIGUSR2, SIG_DFL);
}

static void urgent_and_gone(void) {
    int listener = socket(AF_INET, SOCK_STREAM, 0);
    struct sockaddr_in address = {.sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK)};
    bind(listener, (struct sockaddr *)&address, sizeof address);
    socklen_t length = sizeof address;
    getsockname(listener, (struct sockaddr *)&address, &length);
    listen(listener, 1);
    int sender = socket(AF_INET, SOCK_STREAM, 0);
    connect(sender, (struct sockaddr *)&address, sizeof address);
    int receiver = accept(listener, 0, 0);
    on(SIGUSR1);
    on(SIGURG);
    arm(receiver, SIGUSR1);
    send(sender, "u", 1, MSG_OOB);
    for (int tries = 0; tries < 300 && last_signal != SIGUSR1; tries++)
        usleep(10000);
    report("urgent data, the last signal", receiver);
    close(sender);
    close(receiver);
    close(listener);

    // A datagram to a closed port: the error comes back to its sender (POLL_ERR).
    int closed = socket(AF_INET, SOCK_DGRAM, 0);
    struct sockaddr_in nowhere = {.sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK)};
    bind(closed, (struct sockaddr *)&nowhere, sizeof nowhere);
    getsockname(closed, (struct sockaddr *)&nowhere, &length);
    close(closed);
    int sender_udp = socket(AF_INET, SOCK_DGRAM, 0);
    connect(sender_udp, (struct sockaddr *)&nowhere, sizeof nowhere);
    arm(sender_udp, SIGUSR1);
    count = last_signal = 0;
    send(sender_udp, "x", 1, 0);
    for (int tries = 0; tries < 300 && last_signal != SIGUSR1; tries++)
        usleep(10000);
    report("a datagram to a closed port", sender_udp);
    close(sender_udp);

    int pair[2];
    socketpair(AF_UNIX, SOCK_STREAM, 0, pair);
    arm(pair[0], SIGUSR1);
    shutdown(pair[1], SHUT_RDWR);
    report("the peer shut both ways", pair[0]);
    close(pair[0]);
    close(pair[1]);
    signal(SIGUSR1, SIG_DFL);
    signal(SIGURG, SIG_DFL);
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    guard();
    codes();
    lease_broken();
    urgent_and_gone();
    return 0;
}
