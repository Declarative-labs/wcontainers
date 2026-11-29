// What a fork child gets of mappings marked for fork: a shared anonymous mapping and a private
// file mapping with MADV_DONTFORK are not the child's, and the parent's bytes in them stay; guard
// pages (MADV_GUARD_INSTALL) in a plain mapping, a MADV_WIPEONFORK one and a MADV_DONTFORK one.
// Each child says what it read, or that it faulted.
#define _GNU_SOURCE
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <unistd.h>

#ifndef MADV_GUARD_INSTALL
#define MADV_GUARD_INSTALL 102
#endif

#define PAGE 4096

static void faulted(int signal) {
    (void)signal;
    write(1, "  the child faulted\n", 20);
    _exit(11);
}

// Forks a child that reads the byte at `at` and says what it read.
static void child_reads(const char *label, volatile char *at) {
    printf("%s\n", label);
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        signal(SIGSEGV, faulted);
        char text[64];
        int length = snprintf(text, sizeof text, "  the child read %d\n", at[0]);
        write(1, text, length);
        _exit(0);
    }
    waitpid(child, 0, 0);
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    char *shared = mmap(0, PAGE, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANONYMOUS, -1, 0);
    strcpy(shared, "the parent's");
    madvise(shared, PAGE, MADV_DONTFORK);
    child_reads("a shared anonymous mapping with MADV_DONTFORK", shared);
    printf("  the parent's bytes after: %s\n", shared);

    int fd = open("/tmp/forkmap", O_CREAT | O_TRUNC | O_RDWR, 0600);
    write(fd, "file bytes", 10);
    char *private = mmap(0, PAGE, PROT_READ | PROT_WRITE, MAP_PRIVATE, fd, 0);
    private[0] = 'F';
    madvise(private, PAGE, MADV_DONTFORK);
    child_reads("a private file mapping with MADV_DONTFORK", private);
    printf("  the parent's bytes after: %.10s\n", private);
    // One the parent only read: its page is still the file's.
    char *viewed = mmap(0, PAGE, PROT_READ | PROT_WRITE, MAP_PRIVATE, fd, 0);
    char first = viewed[0];
    madvise(viewed, PAGE, MADV_DONTFORK);
    child_reads("a private file mapping only read, with MADV_DONTFORK", viewed);
    char in_file[11] = {0};
    pread(fd, in_file, 10, 0);
    printf("  the parent's bytes after: %c %.10s, the file's: %s\n", first, viewed, in_file);
    close(fd);
    unlink("/tmp/forkmap");

    static const struct {
        const char *label;
        int advice;
    } kinds[] = {{"a guard page in a plain mapping", -1},
                 {"a guard page in a MADV_WIPEONFORK mapping", MADV_WIPEONFORK},
                 {"a guard page in a MADV_DONTFORK mapping", MADV_DONTFORK}};
    for (unsigned i = 0; i < sizeof kinds / sizeof kinds[0]; i++) {
        char *two = mmap(0, 2 * PAGE, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
        memset(two, 5, 2 * PAGE);
        int guarded = madvise(two + PAGE, PAGE, MADV_GUARD_INSTALL);
        if (kinds[i].advice >= 0)
            madvise(two, 2 * PAGE, kinds[i].advice);
        char label[96];
        snprintf(label, sizeof label, "%s (installed %d)", kinds[i].label, guarded);
        child_reads(label, two + PAGE);
        munmap(two, 2 * PAGE);
    }
    return 0;
}
