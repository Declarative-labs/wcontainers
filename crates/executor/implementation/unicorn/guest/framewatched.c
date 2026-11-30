// Signals in a child, for an embedder that watches what the kernel writes of them: framewatched
// ADDRESS maps six pages at ADDRESS. Page 0 lies just below the alternate stack, pages 1 to 3 are
// the alternate stack, page 4 lies just above it and page 5 holds the word set_tid_address names.
// A SIGURG with its default action (ignored) is taken, which writes nothing. A SIGUSR2 that
// sigaction set to SIG_IGN, with SA_ONSTACK, is sent while blocked and taken as it is unblocked,
// which writes nothing either. Then a SIGUSR1 handler runs on the alternate stack, which writes
// its frame there. The child prints where the frame starts (its siginfo).
#define _GNU_SOURCE
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

#define PAGE 4096

static volatile uint64_t frame_at;

static void on_usr1(int signal, siginfo_t *info, void *context) {
    (void)signal;
    (void)context;
    frame_at = (uint64_t)info;
}

int main(int argc, char **argv) {
    setvbuf(stdout, 0, _IOLBF, 0);
    if (argc < 2)
        return 1;
    char *pages = mmap((void *)strtoul(argv[1], 0, 0), 6 * PAGE, PROT_READ | PROT_WRITE,
                       MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED, -1, 0);
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        syscall(SYS_set_tid_address, pages + 5 * PAGE);
        sigset_t urgent;
        sigemptyset(&urgent);
        sigaddset(&urgent, SIGURG);
        sigprocmask(SIG_BLOCK, &urgent, 0);
        kill(getpid(), SIGURG);
        sigprocmask(SIG_UNBLOCK, &urgent, 0);
        stack_t alternate = {.ss_sp = pages + PAGE, .ss_size = 3 * PAGE, .ss_flags = 0};
        sigaltstack(&alternate, 0);
        struct sigaction ignored = {0};
        ignored.sa_handler = SIG_IGN;
        ignored.sa_flags = SA_ONSTACK;
        sigaction(SIGUSR2, &ignored, 0);
        sigset_t second;
        sigemptyset(&second);
        sigaddset(&second, SIGUSR2);
        sigprocmask(SIG_BLOCK, &second, 0);
        kill(getpid(), SIGUSR2);
        sigprocmask(SIG_UNBLOCK, &second, 0);
        struct sigaction action = {0};
        action.sa_sigaction = on_usr1;
        action.sa_flags = SA_SIGINFO | SA_ONSTACK;
        sigaction(SIGUSR1, &action, 0);
        kill(getpid(), SIGUSR1);
        printf("frame at %#llx\n", (unsigned long long)frame_at);
        syscall(SYS_set_tid_address, 0);
        _exit(0);
    }
    int status = 0;
    waitpid(child, &status, 0);
    printf("child: exited %d\n", WIFEXITED(status) ? WEXITSTATUS(status) : -1);
    return 0;
}
