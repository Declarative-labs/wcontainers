// The registers a core dump shows for a call that a signal dumping core interrupted, read from
// the core file's NT_PRSTATUS note: a call to be restarted is set to run again (the program
// counter on its svc, x0 its first argument), another call's answer is in x0 and the program
// counter after its svc, as arm64's do_signal leaves them before get_signal.
#define _GNU_SOURCE
#include <elf.h>
#include <fcntl.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

#define SVC_0 0xd4000001u

// elf_prstatus: pr_reg (x0 to x30, sp, pc, pstate) starts at byte 112.
#define REGISTERS 112

static int read_fd = -1;

// Prints what the core file holds of the registers: whether its program counter is on an svc or
// right after one, x0 compared with `x0`, and x8.
static void describe(const char *what, int status, uint64_t x0) {
    printf("%s: signal %d core %d\n", what, WIFSIGNALED(status) ? WTERMSIG(status) : -1,
           WCOREDUMP(status) ? 1 : 0);
    int fd = open("core", O_RDONLY);
    if (fd < 0) {
        printf("  no core file\n");
        return;
    }
    struct stat st;
    fstat(fd, &st);
    char *core = malloc(st.st_size);
    long got = 0;
    while (got < st.st_size) {
        long n = read(fd, core + got, st.st_size - got);
        if (n <= 0)
            break;
        got += n;
    }
    close(fd);
    unlink("core");
    Elf64_Ehdr *header = (Elf64_Ehdr *)core;
    Elf64_Phdr *programs = (Elf64_Phdr *)(core + header->e_phoff);
    for (int i = 0; i < header->e_phnum; i++) {
        if (programs[i].p_type != PT_NOTE)
            continue;
        char *note = core + programs[i].p_offset, *end = note + programs[i].p_filesz;
        while (note < end) {
            Elf64_Nhdr *h = (Elf64_Nhdr *)note;
            char *desc = note + sizeof *h + ((h->n_namesz + 3) & ~3u);
            note = desc + ((h->n_descsz + 3) & ~3u);
            if (h->n_type != NT_PRSTATUS)
                continue;
            uint64_t *registers = (uint64_t *)(desc + REGISTERS);
            uint32_t *pc = (uint32_t *)registers[32];
            printf("  on its svc %d, after its svc %d, x0 as expected %d, x8 %lu\n", pc[0] == SVC_0,
                   pc[-1] == SVC_0, registers[0] == x0, (unsigned long)registers[8]);
            free(core);
            return;
        }
    }
    printf("  no NT_PRSTATUS\n");
    free(core);
}

static pid_t start(void (*body)(void)) {
    pid_t child = fork();
    if (child == 0) {
        body();
        _exit(0);
    }
    return child;
}

// Blocked reading a pipe nobody writes: the call is restarted for a signal with no handler.
static char byte;
static void reads(void) { syscall(SYS_read, read_fd, &byte, 1); }

// Blocked in nanosleep, which restarts from restart_syscall.
static struct timespec long_time = {100, 0};
static void sleeps(void) { syscall(SYS_nanosleep, &long_time, 0); }

// Sends itself the signal: the call's answer, 0, is in x0 when the signal comes.
static void sends(void) { syscall(SYS_kill, getpid(), SIGQUIT); }

static void interrupted(const char *what, void (*body)(void), uint64_t x0) {
    pid_t child = start(body);
    usleep(200000);
    kill(child, SIGQUIT);
    int status = 0;
    waitpid(child, &status, 0);
    describe(what, status, x0);
}

int main(void) {
    setvbuf(stdout, NULL, _IONBF, 0);
    if (chdir("/tmp"))
        return 1;
    unlink("core");
    struct rlimit unlimited = {RLIM_INFINITY, RLIM_INFINITY};
    setrlimit(RLIMIT_CORE, &unlimited);
    int fds[2];
    pipe(fds);
    read_fd = fds[0];
    interrupted("a read to be restarted", reads, (uint64_t)read_fd);
    interrupted("a sleep to be restarted from restart_syscall", sleeps, (uint64_t)&long_time);
    pid_t child = start(sends);
    int status = 0;
    waitpid(child, &status, 0);
    describe("a call that answered", status, 0);
    return 0;
}
