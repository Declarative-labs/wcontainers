// What a core dump holds, field by field, past what coredump.c shows: coredumped DIR dumps in DIR.
// The dumping thread's pending and blocked signals and a vector register; a dump by a thread that
// is not the first (the order of the notes, the first thread's state and flags, the call each
// thread is in); the times of the first thread, of another and of reaped children; what each
// coredump_filter value writes of each kind of mapping and of the vDSO, the segments' flags and
// sizes and the NT_FILE entries of files under DIR and of /dev/zero mapped and shared anonymous; a core size limit at the end
// of the first page of memory and a byte under it; an old core replaced; the arguments shown once
// past 80 bytes; a dump whose last segment ends in pages of zeros; and a file mapped and never
// touched. A second argument names the one part to do ("backend" is the old core and the untouched
// file, for a directory on a backend volume).
// The notes of features the described machine lacks are not read, and the psinfo flag bit
// 0x800000, which the reference sets, is left out.
#define _GNU_SOURCE
#include <elf.h>
#include <fcntl.h>
#include <pthread.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/auxv.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/time.h>
#include <sys/wait.h>
#include <unistd.h>

#define PAGE 4096L
#define NT_ARM_SYSTEM_CALL 0x404

static const char *directory;

// The core file read whole.
static struct {
    char *bytes;
    long size;
    Elf64_Ehdr *header;
    Elf64_Phdr *segments;
} core;

static void unread(void) {
    free(core.bytes);
    core.bytes = 0;
    core.size = 0;
}

static int read_core(void) {
    unread();
    int fd = open("core", O_RDONLY);
    if (fd < 0)
        return 0;
    struct stat st;
    fstat(fd, &st);
    core.size = st.st_size;
    core.bytes = malloc(core.size + 1);
    long got = 0;
    while (got < core.size) {
        long n = read(fd, core.bytes + got, core.size - got);
        if (n <= 0)
            break;
        got += n;
    }
    close(fd);
    core.header = (Elf64_Ehdr *)core.bytes;
    core.segments = (Elf64_Phdr *)(core.bytes + core.header->e_phoff);
    return got == core.size && core.size >= (long)sizeof(Elf64_Ehdr);
}

// The `index`-th note of type `type` (from 0), its contents and size; 0 if none.
static char *note(unsigned type, int index, unsigned *size) {
    for (int i = 0; i < core.header->e_phnum; i++) {
        if (core.segments[i].p_type != PT_NOTE)
            continue;
        char *n = core.bytes + core.segments[i].p_offset, *end = n + core.segments[i].p_filesz;
        while (n < end) {
            Elf64_Nhdr *h = (Elf64_Nhdr *)n;
            char *desc = n + sizeof(*h) + ((h->n_namesz + 3) & ~3);
            n = desc + ((h->n_descsz + 3) & ~3);
            if (h->n_type == type && index-- == 0) {
                if (size)
                    *size = h->n_descsz;
                return desc;
            }
        }
    }
    return 0;
}

// The bytes the notes and headers take, as the dump counts what it writes (no padding).
static long written_before_memory(void) {
    long total = sizeof(Elf64_Ehdr) + core.header->e_phnum * sizeof(Elf64_Phdr);
    for (int i = 0; i < core.header->e_phnum; i++) {
        if (core.segments[i].p_type != PT_NOTE)
            continue;
        char *n = core.bytes + core.segments[i].p_offset, *end = n + core.segments[i].p_filesz;
        while (n < end) {
            Elf64_Nhdr *h = (Elf64_Nhdr *)n;
            total += sizeof(*h) + h->n_namesz + h->n_descsz;
            n += sizeof(*h) + ((h->n_namesz + 3) & ~3) + ((h->n_descsz + 3) & ~3);
        }
    }
    return total;
}

// The segment that holds address `address`, or 0.
static Elf64_Phdr *segment_of(unsigned long address) {
    for (int i = 0; i < core.header->e_phnum; i++)
        if (core.segments[i].p_type == PT_LOAD && address >= core.segments[i].p_vaddr &&
            address < core.segments[i].p_vaddr + core.segments[i].p_memsz)
            return &core.segments[i];
    return 0;
}

// Where the last segment's file bytes end.
static long last_segment_end(void) {
    long last = 0;
    for (int i = 0; i < core.header->e_phnum; i++)
        if (core.segments[i].p_type == PT_LOAD)
            last = core.segments[i].p_offset + core.segments[i].p_filesz;
    return last;
}

static void core_limit(long limit) {
    struct rlimit rl = {limit < 0 ? RLIM_INFINITY : (rlim_t)limit, RLIM_INFINITY};
    setrlimit(RLIMIT_CORE, &rl);
}

static int finish(pid_t child) {
    int status = 0;
    waitpid(child, &status, __WALL);
    return WIFSIGNALED(status) ? WTERMSIG(status) * 2 + (WCOREDUMP(status) ? 1 : 0) : -1;
}

static void trap(void) { __asm__ volatile("brk #0"); }

static void *pausing(void *unused) {
    for (;;)
        pause();
    return unused;
}

// The dumping thread's signals and a vector register.
static void registers_and_signals(void) {
    unlink("core");
    pid_t child = fork();
    if (child == 0) {
        sigset_t blocked;
        sigemptyset(&blocked);
        sigaddset(&blocked, SIGHUP);
        sigaddset(&blocked, SIGUSR2);
        sigprocmask(SIG_BLOCK, &blocked, 0);
        raise(SIGUSR2);
        __asm__ volatile("movz x9, #0x3210\n"
                         "movk x9, #0x7654, lsl #16\n"
                         "movk x9, #0xba98, lsl #32\n"
                         "movk x9, #0xfedc, lsl #48\n"
                         "movz x10, #0xcdef\n"
                         "movk x10, #0x89ab, lsl #16\n"
                         "movk x10, #0x4567, lsl #32\n"
                         "movk x10, #0x0123, lsl #48\n"
                         "fmov d20, x9\n"
                         "fmov v20.d[1], x10\n"
                         "brk #0\n"
                         :
                         :
                         : "x9", "x10", "v20");
        _exit(0);
    }
    int ended = finish(child);
    printf("registers and signals: signal %d core %d\n", ended / 2, ended % 2);
    if (!read_core())
        return;
    char *status = note(NT_PRSTATUS, 0, 0);
    char *fp = note(NT_PRFPREG, 0, 0);
    char *call = note(NT_ARM_SYSTEM_CALL, 0, 0);
    printf("  signal %d cursig %d pending %lx blocked %lx\n", *(int *)status, *(short *)(status + 12),
           *(unsigned long *)(status + 16), *(unsigned long *)(status + 24));
    printf("  v20 %016lx %016lx\n", *(unsigned long *)(fp + 20 * 16 + 8),
           *(unsigned long *)(fp + 20 * 16));
    printf("  system call %d\n", *(int *)call);
}

static volatile pid_t second_tid;

static void *dumping_thread(void *unused) {
    second_tid = syscall(SYS_gettid);
    usleep(50000);
    trap();
    return unused;
}

// A thread that is not the first dumps; the first waits in pause.
static void second_thread_dumps(void) {
    unlink("core");
    int report[2];
    pipe(report);
    pid_t child = fork();
    if (child == 0) {
        pthread_t thread;
        pthread_create(&thread, 0, dumping_thread, 0);
        while (!second_tid)
            usleep(1000);
        pid_t tid = second_tid;
        write(report[1], &tid, sizeof tid);
        for (;;)
            pause();
    }
    pid_t tid = 0;
    read(report[0], &tid, sizeof tid);
    close(report[0]);
    close(report[1]);
    int ended = finish(child);
    printf("a second thread dumps: signal %d core %d\n", ended / 2, ended % 2);
    if (!read_core())
        return;
    char *first = note(NT_PRSTATUS, 0, 0), *second = note(NT_PRSTATUS, 1, 0);
    char *info = note(NT_PRPSINFO, 0, 0);
    printf("  first status the dumping thread %d, second the first thread %d\n",
           *(int *)(first + 32) == tid, *(int *)(second + 32) == child);
    printf("  the first thread's state %d %c flag %lx\n", info[0], info[1],
           *(unsigned long *)(info + 8) & ~0x800000UL);
    printf("  system calls: dumping thread %d, the first thread, which waited in pause, %d\n",
           *(int *)note(NT_ARM_SYSTEM_CALL, 0, 0), *(int *)note(NT_ARM_SYSTEM_CALL, 1, 0));
}

static long micros(struct timeval value) { return value.tv_sec * 1000000L + value.tv_usec; }

// Time in the kernel: `reads` megabytes of zeros read (about 0.2 ms each on the reference) and
// `calls` calls of getppid (about 0.1 microseconds each here).
static void kernel_time(int reads, int calls) {
    static char buffer[1 << 20];
    int zero = open("/dev/zero", O_RDONLY);
    for (int i = 0; i < reads; i++)
        read(zero, buffer, sizeof buffer);
    close(zero);
    for (int i = 0; i < calls; i++)
        syscall(SYS_getppid);
}

static int other_report[2];

static void *reading_thread(void *unused) {
    kernel_time(100, 250000);
    struct rusage own;
    getrusage(RUSAGE_THREAD, &own);
    long times[2] = {micros(own.ru_utime), micros(own.ru_stime)};
    write(other_report[1], times, sizeof times);
    for (;;)
        pause();
    return unused;
}

// The first thread's times are the process's, another thread's its own, and the children's are
// those of the children reaped (`fill_prstatus`); each against getrusage.
static void times(void) {
    unlink("core");
    int report[2];
    pipe(report);
    pipe(other_report);
    pid_t child = fork();
    if (child == 0) {
        pid_t grandchild = fork();
        if (grandchild == 0) {
            kernel_time(100, 250000);
            _exit(0);
        }
        waitpid(grandchild, 0, 0);
        pthread_t thread;
        pthread_create(&thread, 0, reading_thread, 0);
        long other[2];
        read(other_report[0], other, sizeof other);
        kernel_time(200, 400000);
        struct rusage self, children;
        getrusage(RUSAGE_SELF, &self);
        getrusage(RUSAGE_CHILDREN, &children);
        long all[6] = {micros(self.ru_utime),     micros(self.ru_stime), micros(children.ru_utime),
                       micros(children.ru_stime), other[0],              other[1]};
        write(report[1], all, sizeof all);
        trap();
    }
    long all[6] = {0};
    read(report[0], all, sizeof all);
    int ended = finish(child);
    printf("times: signal %d core %d\n", ended / 2, ended % 2);
    if (!read_core())
        return;
    char *first = note(NT_PRSTATUS, 0, 0), *second = note(NT_PRSTATUS, 1, 0);
    // pr_utime, pr_stime, pr_cutime, pr_cstime: four timevals at 48.
    long *t = (long *)(first + 48), *u = (long *)(second + 48);
    long user = t[0] * 1000000 + t[1], system = t[2] * 1000000 + t[3];
    long child_user = t[4] * 1000000 + t[5], child_system = t[6] * 1000000 + t[7];
    long other_user = u[0] * 1000000 + u[1], other_system = u[2] * 1000000 + u[3];
    printf("  microseconds below a million %d\n",
           t[1] < 1000000 && t[3] < 1000000 && t[5] < 1000000 && t[7] < 1000000);
    printf("  the process's time within 15 ms of its own %d, its system time %d\n",
           labs(user + system - all[0] - all[1]) <= 15000, labs(system - all[1]) <= 15000);
    printf("  the children's user time %d, system time %d\n", child_user == all[2],
           child_system == all[3]);
    printf("  the other thread's time within 15 ms of its own %d, its system time %d\n",
           labs(other_user + other_system - all[4] - all[5]) <= 15000,
           labs(other_system - all[5]) <= 15000);
    printf("  system time over 25 ms %d, the other thread's over 12 ms %d, the children's over 10 ms"
           " %d\n",
           all[1] > 25000, all[5] > 12000, all[3] > 10000);
}

// Mappings of each kind, made once and inherited by every dumping child.
static struct {
    const char *name;
    char *at;
    long pages;
} regions[11];

static char *map_file(const char *name, int mode, const char *first, int flags, int prot,
                      int unlinked) {
    char path[256];
    snprintf(path, sizeof path, "%s/%s", directory, name);
    unlink(path);
    int fd = open(path, O_CREAT | O_RDWR, mode);
    char page[PAGE];
    memset(page, 0, sizeof page);
    strcpy(page, first);
    write(fd, page, sizeof page);
    memset(page, 0, sizeof page);
    write(fd, page, sizeof page);
    char *at = mmap(0, 2 * PAGE, prot, flags, fd, 0);
    close(fd);
    if (unlinked)
        unlink(path);
    return at;
}

static void make_regions(void) {
    char *anonymous = mmap(0, 2 * PAGE, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    strcpy(anonymous, "anonymous private");
    char *shared = mmap(0, 2 * PAGE, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANONYMOUS, -1, 0);
    strcpy(shared, "anonymous shared");
    regions[0] = (typeof(regions[0])){"anonymous private", anonymous, 2};
    regions[1] = (typeof(regions[1])){"anonymous shared", shared, 2};
    regions[2] = (typeof(regions[2])){
        "file private", map_file("dumped-private", 0644, "file private", MAP_PRIVATE, PROT_READ | PROT_WRITE, 0), 2};
    regions[3] = (typeof(regions[3])){
        "file private written", map_file("dumped-written", 0644, "file written", MAP_PRIVATE, PROT_READ | PROT_WRITE, 0), 2};
    regions[4] = (typeof(regions[4])){
        "file shared", map_file("dumped-shared", 0644, "file shared", MAP_SHARED, PROT_READ | PROT_WRITE, 0), 2};
    regions[5] = (typeof(regions[5])){
        "file shared unlinked", map_file("dumped-unlinked", 0644, "file unlinked", MAP_SHARED, PROT_READ | PROT_WRITE, 1), 2};
    regions[6] = (typeof(regions[6])){
        "file with ELF's magic", map_file("dumped-elf", 0644, "\x7f" "ELF magic", MAP_PRIVATE, PROT_READ, 0), 2};
    regions[7] = (typeof(regions[7])){
        "executable file", map_file("dumped-executable", 0755, "not ELF", MAP_PRIVATE, PROT_READ, 0), 2};
    int zero = open("/dev/zero", O_RDONLY);
    char *zeros = mmap(0, 2 * PAGE, PROT_READ | PROT_WRITE, MAP_PRIVATE, zero, 0);
    close(zero);
    strcpy(zeros, "zero private");
    regions[8] = (typeof(regions[8])){"/dev/zero private", zeros, 2};
    // Executable by its owner and group only, and by its group and others only.
    regions[9] = (typeof(regions[9])){
        "file executable but by others", map_file("dumped-owner-group", 0750, "not ELF", MAP_PRIVATE, PROT_READ, 0), 2};
    regions[10] = (typeof(regions[10])){
        "file executable but by its owner", map_file("dumped-group-others", 0651, "not ELF", MAP_PRIVATE, PROT_READ, 0), 2};
}

static void filter(unsigned value) {
    unlink("core");
    pid_t child = fork();
    if (child == 0) {
        regions[3].at[0] = 'F';
        char text[16];
        int length = snprintf(text, sizeof text, "0x%x", value);
        int fd = open("/proc/self/coredump_filter", O_WRONLY);
        write(fd, text, length);
        close(fd);
        trap();
    }
    int ended = finish(child);
    printf("filter %x: signal %d core %d\n", value, ended / 2, ended % 2);
    if (!read_core())
        return;
    for (unsigned i = 0; i < sizeof regions / sizeof regions[0]; i++) {
        Elf64_Phdr *segment = segment_of((unsigned long)regions[i].at);
        if (!segment) {
            printf("  %s: no segment\n", regions[i].name);
            continue;
        }
        printf("  %s: pages written %ld of %ld, flags %x\n", regions[i].name,
               (long)segment->p_filesz / PAGE, (long)segment->p_memsz / PAGE, segment->p_flags);
    }
    // The vDSO is written whole whatever the filter.
    Elf64_Phdr *vdso = segment_of(getauxval(AT_SYSINFO_EHDR));
    printf("  the vDSO written whole %d\n", vdso && vdso->p_filesz == vdso->p_memsz);
    if (value != 0x33)
        return;
    // The NT_FILE entries of the files under the directory and of shared anonymous memory.
    char *files = note(NT_FILE, 0, 0);
    long count = *(long *)files;
    char *name = files + 16 + count * 24;
    for (long k = 0; k < count; k++) {
        long *range = (long *)(files + 16 + k * 24);
        const char *shown = strrchr(name, '/');
        if (strstr(name, "/dumped-") || strstr(name, "/dev/zero"))
            printf("  file %s pages %ld offset %ld\n", shown ? shown + 1 : name,
                   (range[1] - range[0]) / PAGE, range[2]);
        name += strlen(name) + 1;
    }
}

// A core size limit that ends at the end of the first page of memory written, and a byte under.
static void limit_at_a_page(void) {
    unread();
    unlink("core");
    core_limit(-1);
    pid_t child = fork();
    if (child == 0)
        trap();
    finish(child);
    if (!read_core())
        return;
    long headers = written_before_memory();
    long memory_at = 0, notes_end = 0;
    for (int i = 0; i < core.header->e_phnum; i++)
        if (core.segments[i].p_type == PT_NOTE)
            notes_end = core.segments[i].p_offset + core.segments[i].p_filesz;
    for (int i = 0; i < core.header->e_phnum; i++)
        if (core.segments[i].p_type == PT_LOAD) {
            memory_at = core.segments[i].p_offset;
            break;
        }
    printf("memory starts at the first page past the notes %d\n",
           memory_at == (notes_end + PAGE - 1) / PAGE * PAGE);
    // The parent's own mappings must stay as they were for the next dumps' notes to match.
    unread();
    for (int under = 0; under < 2; under++) {
        unlink("core");
        core_limit(headers + PAGE - under);
        child = fork();
        if (child == 0)
            trap();
        int ended = finish(child);
        long size = read_core() ? core.size : 0;
        unread();
        printf("a limit at the first page's end%s: core %d, memory written %d, ends at a page %d\n",
               under ? ", less a byte" : "", ended % 2, size > memory_at,
               size > memory_at && (size - memory_at) % PAGE == 0);
    }
    core_limit(-1);
}

// A file named core already there, with a second name, is replaced; the second name keeps it.
static void old_core(void) {
    unlink("core");
    unlink("kept");
    int fd = open("core", O_CREAT | O_WRONLY, 0644);
    write(fd, "old core", 8);
    close(fd);
    link("core", "kept");
    pid_t child = fork();
    if (child == 0)
        trap();
    int ended = finish(child);
    char text[16] = "";
    fd = open("kept", O_RDONLY);
    read(fd, text, 8);
    close(fd);
    struct stat kept;
    stat("kept", &kept);
    int elf = read_core() && !memcmp(core.bytes, "\x7f" "ELF", 4);
    printf("an old core: signal %d core %d, the old one kept %s with %ld links, the new one ELF %d,"
           " whole %d\n",
           ended / 2, ended % 2, text, (long)kept.st_nlink, elf, elf && last_segment_end() == core.size);
    unlink("kept");
}

// The arguments shown: the first 79 bytes, each NUL a space.
static void long_arguments(const char *self) {
    unlink("core");
    pid_t child = fork();
    if (child == 0) {
        char *arguments[] = {"coredumped", (char *)directory, "trap",
                             "0123456789012345678901234567890123456789012345678901234567890123456789"
                             "0123456789",
                             0};
        execv(self, arguments);
        _exit(1);
    }
    int ended = finish(child);
    printf("long arguments: signal %d core %d\n", ended / 2, ended % 2);
    if (!read_core())
        return;
    char *info = note(NT_PRPSINFO, 0, 0);
    printf("  shown %.80s|\n", info + 56);
}

// A file mapped and never touched, which the dump is the first to read (on a backend volume, from
// the backend): the core holds its bytes.
static void untouched_file(void) {
    unlink("core");
    char *mapped = map_file("dumped-untouched", 0644, "untouched file bytes", MAP_PRIVATE, PROT_READ, 0);
    pid_t child = fork();
    if (child == 0) {
        int fd = open("/proc/self/coredump_filter", O_WRONLY);
        write(fd, "0x4", 3);
        close(fd);
        trap();
    }
    int ended = finish(child);
    printf("an untouched file: signal %d core %d", ended / 2, ended % 2);
    Elf64_Phdr *segment = read_core() ? segment_of((unsigned long)mapped) : 0;
    if (segment && segment->p_filesz && segment->p_offset + 20 <= (unsigned long)core.size)
        printf(", the core holds %.20s\n", core.bytes + segment->p_offset);
    else
        printf(", its bytes not in the core\n");
    munmap(mapped, 2 * PAGE);
}

// A segment above the others but the stack, whose last page is zeros, with only private file
// mappings written: the dump ends in a hole, and the file still reaches the segment's end.
static void ending_in_a_hole(void) {
    unlink("core");
    FILE *maps = fopen("/proc/self/maps", "r");
    char line[512];
    unsigned long stack = 0, highest = 0;
    while (fgets(line, sizeof line, maps)) {
        unsigned long start, end;
        sscanf(line, "%lx-%lx", &start, &end);
        if (strstr(line, "[stack]"))
            stack = start;
        else if (!stack && end > highest)
            highest = end;
    }
    fclose(maps);
    unsigned long at = (stack - 64 * PAGE * 16) & ~(PAGE - 1);
    if (!stack || at < highest + PAGE) {
        printf("a dump ending in a hole: no room\n");
        return;
    }
    char path[256];
    snprintf(path, sizeof path, "%s/dumped-hole", directory);
    int fd = open(path, O_CREAT | O_RDWR | O_TRUNC, 0644);
    char page[PAGE];
    memset(page, 'h', sizeof page);
    write(fd, page, sizeof page);
    memset(page, 0, sizeof page);
    write(fd, page, sizeof page);
    char *mapped = mmap((void *)at, 2 * PAGE, PROT_READ, MAP_PRIVATE | MAP_FIXED_NOREPLACE, fd, 0);
    close(fd);
    pid_t child = fork();
    if (child == 0) {
        fd = open("/proc/self/coredump_filter", O_WRONLY);
        write(fd, "4", 1);
        close(fd);
        trap();
    }
    int ended = finish(child);
    int got = read_core();
    Elf64_Phdr *segment = got ? segment_of((unsigned long)mapped) : 0;
    printf("a dump ending in a hole: signal %d core %d, mapped %d, its pages %ld, the file reaches"
           " the last segment's end %d\n",
           ended / 2, ended % 2, mapped == (char *)at, segment ? (long)segment->p_filesz / PAGE : -1,
           got && last_segment_end() == core.size);
    munmap(mapped, 2 * PAGE);
    unlink(path);
}

int main(int argc, char **argv) {
    setvbuf(stdout, 0, _IOLBF, 0);
    directory = argc > 1 ? argv[1] : "/tmp";
    if (argc > 2 && !strcmp(argv[2], "trap"))
        trap();
    if (chdir(directory))
        return 1;
    core_limit(-1);
    // A second argument names the one part to do; "backend" is the old core and the untouched file.
    const char *only = argc > 2 ? argv[2] : "";
#define PART(name) (!*only || !strcmp(only, name))
    if (PART("old") || PART("backend"))
        old_core();
    if (PART("untouched") || PART("backend"))
        untouched_file();
    if (PART("signals"))
        registers_and_signals();
    if (PART("second"))
        second_thread_dumps();
    if (PART("times"))
        times();
    if (PART("filters")) {
        make_regions();
        unsigned filters[] = {0x0, 0x1, 0x2, 0x4, 0x8, 0x10, 0x33};
        for (unsigned i = 0; i < sizeof filters / sizeof filters[0]; i++)
            filter(filters[i]);
    }
    if (PART("limit"))
        limit_at_a_page();
    if (PART("arguments"))
        long_arguments(argv[0]);
    if (PART("hole"))
        ending_in_a_hole();
    unlink("core");
    unread();
    return 0;
}
