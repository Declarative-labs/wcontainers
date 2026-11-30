// What a core dump holds of memory only the dump reads: three pages, the middle one filled with a
// pattern by the parent, then a child that never touches them aborts, dumping core in /tmp. The
// parent finds the segment that holds the pages in the core file and prints the middle page's
// first and last bytes as the file has them.
#define _GNU_SOURCE
#include <dirent.h>
#include <elf.h>
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

#define PAGE 4096

// Removes every file of /tmp whose name starts with "core"; gives the last one's name in `found`.
static int cores(char *found, size_t size, int remove) {
    int count = 0;
    DIR *directory = opendir("/tmp");
    struct dirent *entry;
    while (directory && (entry = readdir(directory))) {
        if (strncmp(entry->d_name, "core", 4) != 0)
            continue;
        count++;
        if (found)
            snprintf(found, size, "/tmp/%s", entry->d_name);
        if (remove) {
            char path[300];
            snprintf(path, sizeof path, "/tmp/%s", entry->d_name);
            unlink(path);
        }
    }
    if (directory)
        closedir(directory);
    return count;
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    if (chdir("/tmp"))
        return 1;
    cores(0, 0, 1);
    unsigned char *pages = mmap(0, 3 * PAGE, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    for (int i = 0; i < PAGE; i++)
        pages[PAGE + i] = (unsigned char)('a' + i % 26);
    struct rlimit unlimited = {RLIM_INFINITY, RLIM_INFINITY};
    setrlimit(RLIMIT_CORE, &unlimited);
    fflush(stdout);
    pid_t child = fork();
    if (child == 0)
        abort();
    int status = 0;
    waitpid(child, &status, 0);
    printf("child: signal %d core %d\n", WIFSIGNALED(status) ? WTERMSIG(status) : -1,
           WCOREDUMP(status) ? 1 : 0);
    char name[300] = "";
    printf("core files: %d\n", cores(name, sizeof name, 0));
    int fd = open(name, O_RDONLY);
    Elf64_Ehdr header;
    if (fd < 0 || pread(fd, &header, sizeof header, 0) != sizeof header) {
        printf("no core read\n");
        return 0;
    }
    unsigned long wanted = (unsigned long)pages + PAGE;
    for (int i = 0; i < header.e_phnum; i++) {
        Elf64_Phdr segment;
        pread(fd, &segment, sizeof segment, header.e_phoff + (off_t)i * header.e_phentsize);
        if (segment.p_type != PT_LOAD || wanted < segment.p_vaddr ||
            wanted + PAGE > segment.p_vaddr + segment.p_filesz)
            continue;
        unsigned char first[8], last[8];
        off_t at = (off_t)(segment.p_offset + (wanted - segment.p_vaddr));
        pread(fd, first, sizeof first, at);
        pread(fd, last, sizeof last, at + PAGE - sizeof last);
        printf("the middle page in the core: starts %.8s ends %.8s\n", first, last);
    }
    close(fd);
    cores(0, 0, 1);
    return 0;
}
