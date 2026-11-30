// Waits: waitpid(INT_MIN) is ESRCH, waitid for process 0 or a negative group EINVAL, waitid for
// stops only passes over an ended child, and takes __WALL and __WCLONE; a stopped child is
// reported only with WUNTRACED, a continued one only with WCONTINUED; the resource use wait4
// reports for a child that touched 64 MiB, spun on the CPU and made many calls: its peak in KiB
// within bounds, and user time at least what the child counted for itself and not much more; and
// wait4 for a negative group whose leader was reaped first.
#define _GNU_SOURCE
#include <errno.h>
#include <limits.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    errno = 0;
    printf("waitpid(INT_MIN): %d %s\n", waitpid(INT_MIN, 0, WNOHANG), strerror(errno));
    siginfo_t info;
    errno = 0;
    printf("waitid(P_PID, 0): %d %s\n", waitid(P_PID, 0, &info, WEXITED | WNOHANG),
           strerror(errno));
    errno = 0;
    printf("waitid(P_PGID, -1): %d %s\n", waitid(P_PGID, (id_t)-1, &info, WEXITED | WNOHANG),
           strerror(errno));

    // An ended child does not count for a wait that takes only stops; __WALL and __WCLONE are
    // options waitid takes.
    fflush(stdout);
    pid_t ended = fork();
    if (ended == 0)
        _exit(3);
    usleep(100000);
    errno = 0;
    printf("waitid for stops only, with an ended child: %d %s\n",
           waitid(P_ALL, 0, &info, WSTOPPED | WNOHANG), strerror(errno));
    errno = 0;
    printf("waitid with __WALL: %d %s\n", waitid(P_ALL, 0, &info, WEXITED | WNOWAIT | __WALL),
           strerror(errno));
    errno = 0;
    printf("waitid with __WCLONE: %d %s\n",
           waitid(P_ALL, 0, &info, WEXITED | WNOHANG | __WCLONE), strerror(errno));
    waitpid(ended, 0, 0);

    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        for (;;)
            pause();
    }
    kill(child, SIGSTOP);
    usleep(100000);
    int status = 0;
    printf("a stopped child, WNOHANG alone: %d\n", waitpid(child, &status, WNOHANG));
    pid_t got = waitpid(child, &status, WNOHANG | WUNTRACED);
    printf("with WUNTRACED: it %d, stopped %d by %d\n", got == child, WIFSTOPPED(status),
           WSTOPSIG(status));
    kill(child, SIGCONT);
    usleep(100000);
    printf("continued, WNOHANG alone: %d\n", waitpid(child, &status, WNOHANG));
    got = waitpid(child, &status, WNOHANG | WCONTINUED);
    printf("with WCONTINUED: it %d, continued %d\n", got == child, WIFCONTINUED(status));
    kill(child, SIGKILL);
    waitpid(child, &status, 0);

    int report[2];
    pipe(report);
    fflush(stdout);
    child = fork();
    if (child == 0) {
        size_t size = 64 << 20;
        char *touched = mmap(0, size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
        for (size_t at = 0; at < size; at += 4096)
            touched[at] = 1;
        volatile unsigned long spin = 0;
        for (unsigned long i = 0; i < 20000000; i++)
            spin += i;
        // Time in the kernel too, which user time leaves out.
        for (int i = 0; i < 200000; i++)
            syscall(SYS_getppid);
        struct rusage own;
        getrusage(RUSAGE_SELF, &own);
        long micros = own.ru_utime.tv_sec * 1000000L + own.ru_utime.tv_usec;
        write(report[1], &micros, sizeof micros);
        _exit(0);
    }
    long own_micros = 0;
    read(report[0], &own_micros, sizeof own_micros);
    struct rusage usage;
    wait4(child, &status, 0, &usage);
    long reported = usage.ru_utime.tv_sec * 1000000L + usage.ru_utime.tv_usec;
    printf("wait4's peak between 32 and 1024 MiB: %d\n",
           usage.ru_maxrss >= 32 * 1024 && usage.ru_maxrss < 1024 * 1024);
    printf("wait4's user time at least the child's own: %d, the child counted some %d\n",
           reported >= own_micros, own_micros > 0);
    printf("wait4's user time no more than its own plus 10 ms: %d\n",
           reported <= own_micros + 10000);

    // wait4 for a negative number: any child in that group, though its leader was reaped first.
    fflush(stdout);
    pid_t leader = fork();
    if (leader == 0) {
        setpgid(0, 0);
        for (;;)
            pause();
    }
    setpgid(leader, leader);
    pid_t member = fork();
    if (member == 0) {
        setpgid(0, leader);
        for (;;)
            pause();
    }
    setpgid(member, leader);
    kill(leader, SIGKILL);
    waitpid(leader, &status, 0);
    kill(member, SIGKILL);
    got = wait4(-leader, &status, 0, &usage);
    printf("wait4 for the group of a reaped leader: %s, killed by %d\n",
           got == member ? "the member" : got < 0 ? strerror(errno) : "another",
           WIFSIGNALED(status) ? WTERMSIG(status) : -1);
    return 0;
}
