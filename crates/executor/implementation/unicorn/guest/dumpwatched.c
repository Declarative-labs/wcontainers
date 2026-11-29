// A core dump of a buffer only the dump reads: dumpwatched ADDRESS PAGES maps PAGES pages at
// ADDRESS and fills them, then forks a child with a second thread that never touches the buffer
// and aborts, dumping core into /tmp. Prints how the child ended.
#define _GNU_SOURCE
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

static void *sleeper(void *unused) {
    for (;;)
        pause();
    return unused;
}

int main(int argc, char **argv) {
    setvbuf(stdout, 0, _IOLBF, 0);
    if (argc < 3 || chdir("/tmp"))
        return 1;
    unsigned long address = strtoul(argv[1], 0, 0);
    unsigned long pages = strtoul(argv[2], 0, 0);
    char *buffer = mmap((void *)address, pages * 4096, PROT_READ | PROT_WRITE,
                        MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED, -1, 0);
    memset(buffer, 'b', pages * 4096);
    struct rlimit unlimited = {RLIM_INFINITY, RLIM_INFINITY};
    setrlimit(RLIMIT_CORE, &unlimited);
    unlink("core");
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        pthread_t thread;
        pthread_create(&thread, 0, sleeper, 0);
        usleep(50000);
        abort();
    }
    int status = 0;
    waitpid(child, &status, 0);
    printf("child: signalled %d signal %d core %d\n", WIFSIGNALED(status),
           WIFSIGNALED(status) ? WTERMSIG(status) : -1, WCOREDUMP(status) ? 1 : 0);
    unlink("core");
    return 0;
}
