// A call a seccomp filter answered with SECCOMP_RET_ERRNO, then a read on an empty pipe that a
// signal interrupts: the filter's answer must not change how the read ends. With SA_RESTART
// signal(7) restarts the read, which then takes the byte written after the handler ran; without it
// the read answers EINTR. Each case runs in a child of its own, once without a filter and once
// after getppid was answered with errno 5. The parent sends the signal only when the child is
// asleep in the read, and writes the byte only after the handler has run, so the order is fixed.
#define _GNU_SOURCE
#include <errno.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <signal.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

static int told[2];

static void on_usr1(int signal) {
    (void)signal;
    write(told[1], "h", 1);
}

// The state letter of /proc/PID/stat, or '?'.
static char state_of(pid_t pid) {
    char path[64], text[512];
    snprintf(path, sizeof path, "/proc/%d/stat", pid);
    FILE *file = fopen(path, "r");
    if (!file)
        return '?';
    size_t size = fread(text, 1, sizeof text - 1, file);
    fclose(file);
    text[size] = 0;
    char *end = strrchr(text, ')');
    return end && end[1] && end[2] ? end[2] : '?';
}

static void attempt(const char *label, int filtered, int restart) {
    int data[2];
    pipe(data);
    pipe(told);
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        struct sigaction action = {0};
        action.sa_handler = on_usr1;
        action.sa_flags = restart ? SA_RESTART : 0;
        sigaction(SIGUSR1, &action, 0);
        if (filtered) {
            struct sock_filter program[] = {
                BPF_STMT(BPF_LD | BPF_W | BPF_ABS, offsetof(struct seccomp_data, nr)),
                BPF_JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_getppid, 0, 1),
                BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | 5),
                BPF_STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
            };
            struct sock_fprog whole = {sizeof program / sizeof program[0], program};
            prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0);
            if (syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER, 0, &whole) != 0)
                printf("%s: install errno %d\n", label, errno);
        }
        errno = 0;
        long parent = syscall(SYS_getppid);
        int parent_errno = parent < 0 ? errno : 0;
        write(told[1], "r", 1);
        char byte = 0;
        errno = 0;
        long got = read(data[0], &byte, 1);
        int got_errno = got < 0 ? errno : 0;
        printf("%s: getppid errno %d; read %ld errno %d byte %c\n", label, parent_errno, got,
               got_errno, byte ? byte : '-');
        _exit(0);
    }
    char note = 0;
    read(told[0], &note, 1);
    for (int i = 0; i < 100000 && state_of(child) != 'S'; i++)
        usleep(1000);
    kill(child, SIGUSR1);
    read(told[0], &note, 1);
    write(data[1], "x", 1);
    int status = 0;
    waitpid(child, &status, 0);
    printf("%s: child %s %d\n", label, WIFEXITED(status) ? "exited" : "killed by",
           WIFEXITED(status) ? WEXITSTATUS(status) : WTERMSIG(status));
    close(data[0]);
    close(data[1]);
    close(told[0]);
    close(told[1]);
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    attempt("restart, no filter", 0, 1);
    attempt("restart, after a filter's errno", 1, 1);
    attempt("no restart, no filter", 0, 0);
    attempt("no restart, after a filter's errno", 1, 0);
    return 0;
}
