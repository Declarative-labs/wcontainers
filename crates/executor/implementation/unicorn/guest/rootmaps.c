// A file of the root, mapped before anything reads it: the bytes of pages here and there, private
// and shared, against what pread gives, and each page's checksum.
#define _GNU_SOURCE
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>

#define PAGE 4096

static uint32_t checksum(const unsigned char *bytes, size_t length) {
    uint32_t hash = 2166136261u;
    for (size_t i = 0; i < length; i++)
        hash = (hash ^ bytes[i]) * 16777619u;
    return hash;
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    const char *path = "/bin/busybox";
    int fd = open(path, O_RDONLY);
    struct stat st;
    fstat(fd, &st);
    size_t pages = st.st_size / PAGE;
    static const int flags[] = {MAP_PRIVATE, MAP_SHARED};
    for (int f = 0; f < 2; f++) {
        unsigned char *mapped = mmap(0, st.st_size, PROT_READ, flags[f], fd, 0);
        const size_t wanted[] = {pages / 2, 5, pages - 1, pages / 3};
        for (int i = 0; i < 4; i++) {
            size_t page = wanted[i];
            unsigned char read_back[PAGE];
            pread(fd, read_back, PAGE, page * PAGE);
            printf("%s page %s: the same as pread %d, checksum %08x\n",
                   f ? "shared" : "private", i == 2 ? "last" : i == 1 ? "5" : "inner",
                   memcmp(mapped + page * PAGE, read_back, PAGE) == 0,
                   checksum(mapped + page * PAGE, PAGE));
        }
        munmap(mapped, st.st_size);
    }
    close(fd);
    return 0;
}
