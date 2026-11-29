// A signal inside a restartable sequence, for an embedder that watches what the kernel reads and
// writes of it: rseqwatched ADDRESS maps a page at ADDRESS and puts there, for the embedder, the
// address of the area's rseq_cs field, of the section's descriptor and of its abort address. The
// area and the descriptor are each on a page of their own.
#define _GNU_SOURCE
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <unistd.h>

#define RSEQ_SIG 0xd428bc00
#define PAGE 4096

struct rseq_cs {
    uint32_t version;
    uint32_t flags;
    uint64_t start_ip;
    uint64_t post_commit_offset;
    uint64_t abort_ip;
};

struct rseq_area {
    uint32_t cpu_id_start;
    uint32_t cpu_id;
    uint64_t rseq_cs;
    uint32_t flags;
    uint32_t node_id;
    uint32_t mm_cid;
    char end[];
};

static struct rseq_area area __attribute__((aligned(PAGE)));
static struct rseq_cs descriptor __attribute__((aligned(PAGE)));

// in_section(&area.rseq_cs, &descriptor, pid, signal): arms the section, then inside it makes
// the call kill(pid, signal). Returns 1 when it ran to its end, 2 from the abort address.
long in_section(uint64_t *armed, struct rseq_cs *cs, long pid, long signal);
extern char section_start[], section_end[], section_abort[];

__asm__(".text\n"
        ".global in_section\n"
        "in_section:\n"
        "    str x1, [x0]\n"
        "    mov x0, x2\n"
        "    mov x1, x3\n"
        "    mov x8, #129\n"
        ".global section_start\n"
        "section_start:\n"
        "    svc #0\n"
        "    mov x0, #1\n"
        ".global section_end\n"
        "section_end:\n"
        "    ret\n"
        "    .inst 0xd428bc00\n"
        ".global section_abort\n"
        "section_abort:\n"
        "    mov x0, #2\n"
        "    ret\n");

static volatile int handled;
static void on_signal(int signal) {
    (void)signal;
    handled++;
}

int main(int argc, char **argv) {
    setvbuf(stdout, 0, _IOLBF, 0);
    if (argc < 2)
        return 1;
    uint64_t *told = mmap((void *)strtoul(argv[1], 0, 0), PAGE, PROT_READ | PROT_WRITE,
                          MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED, -1, 0);
    long registered = syscall(SYS_rseq, &area, 32, 0, RSEQ_SIG);
    descriptor = (struct rseq_cs){0, 0, (uint64_t)section_start,
                                  (uint64_t)(section_end - section_start), (uint64_t)section_abort};
    told[0] = (uint64_t)&area.rseq_cs;
    told[1] = (uint64_t)&descriptor;
    told[2] = (uint64_t)section_abort;
    signal(SIGUSR1, on_signal);
    long result = in_section(&area.rseq_cs, &descriptor, getpid(), SIGUSR1);
    printf("rseq %ld; returned %ld, handled %d, rseq_cs %s\n", registered, result, handled,
           area.rseq_cs ? "set" : "cleared");
    return 0;
}
