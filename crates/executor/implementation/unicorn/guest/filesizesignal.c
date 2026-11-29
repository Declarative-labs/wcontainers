// A write past RLIMIT_FSIZE: SIGXFSZ, sent by the kernel as from the writer itself (SI_USER, its
// own process and user), and the write cut at the limit, then EFBIG; with no handler the signal
// ends the writer.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

static volatile int got_signal, got_code, from_me, from_root;

static void record(int signal, siginfo_t *info, void *context) {
    (void)context;
    got_signal = signal;
    got_code = info->si_code;
    from_me = info->si_pid == getpid();
    from_root = info->si_uid == 0;
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    static char bytes[3000];
    memset(bytes, 'x', sizeof bytes);
    struct rlimit no_core = {0, 0};
    setrlimit(RLIMIT_CORE, &no_core);
    struct rlimit small = {1000, 1000};
    setrlimit(RLIMIT_FSIZE, &small);

    struct sigaction action = {0};
    action.sa_sigaction = record;
    action.sa_flags = SA_SIGINFO;
    sigaction(SIGXFSZ, &action, 0);
    int fd = open("/tmp/limited", O_CREAT | O_TRUNC | O_WRONLY, 0600);
    long first = write(fd, bytes, sizeof bytes);
    printf("first write: %ld, signal %d code %d from me %d from root %d\n", first, got_signal,
           got_code, from_me, from_root);
    got_signal = 0;
    errno = 0;
    long second = write(fd, bytes, 10);
    printf("second write: %ld %s, signal %d\n", second, errno == EFBIG ? "EFBIG" : "", got_signal);
    close(fd);

    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        signal(SIGXFSZ, SIG_DFL);
        int child_fd = open("/tmp/limited", O_WRONLY | O_APPEND);
        write(child_fd, bytes, 10);
        _exit(0);
    }
    int status = 0;
    waitpid(child, &status, 0);
    printf("a writer with no handler: signalled %d signal %d\n", WIFSIGNALED(status),
           WIFSIGNALED(status) ? WTERMSIG(status) : -1);
    unlink("/tmp/limited");
    return 0;
}
