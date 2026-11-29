// What rt_sigreturn takes back from a frame its handler changed, each case in a child of its own:
// the records it accepts and the ones it refuses with SIGSEGV (a vector record of the wrong size
// or twice, an unknown record, a record off a 16 byte boundary, one too small or of no size, one
// past the area, records that fill the area with no end, an end with a size), a processor state it
// refuses, and what it puts back: the vector unit's status and control, and the mask without
// SIGKILL and SIGSTOP.
#define _GNU_SOURCE
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <ucontext.h>
#include <unistd.h>

#define FPSIMD_MAGIC 0x46508001u
#define ESR_MAGIC 0x45535201u
#define AREA 4096

struct record_head {
    uint32_t magic;
    uint32_t size;
};

// How the handler changes its frame.
static int change;

static struct record_head *at_record(ucontext_t *uc, unsigned offset) {
    return (struct record_head *)((char *)uc->uc_mcontext.__reserved + offset);
}

// The first record after the vectors (FPSIMD is first, 528 bytes).
#define AFTER_FPSIMD 528

static void edit(int signal, siginfo_t *info, void *context) {
    (void)signal;
    (void)info;
    ucontext_t *uc = context;
    struct record_head *fpsimd = at_record(uc, 0);
    struct record_head *next = at_record(uc, AFTER_FPSIMD);
    // Whatever follows the vectors (an ESR record for a fault, else the end) is replaced.
    switch (change) {
    case 1: // the vector record's size wrong
        fpsimd->size = 8;
        break;
    case 2: // an unknown record, then the end
        *next = (struct record_head){0x12345678, 16};
        *at_record(uc, AFTER_FPSIMD + 16) = (struct record_head){0, 0};
        break;
    case 3: // a record whose size leaves the next off a 16 byte boundary
        *next = (struct record_head){ESR_MAGIC, 24};
        *at_record(uc, AFTER_FPSIMD + 24) = (struct record_head){0, 0};
        break;
    case 4: // a record smaller than its header
        *next = (struct record_head){ESR_MAGIC, 4};
        break;
    case 5: // a record past the area's end
        *next = (struct record_head){ESR_MAGIC, AREA};
        break;
    case 6: // records that fill the area, with no room for the end
        *next = (struct record_head){ESR_MAGIC, AREA - AFTER_FPSIMD};
        break;
    case 7: // an end with a size
        *next = (struct record_head){0, 16};
        break;
    case 8: // the vectors twice
        memcpy(next, fpsimd, 528);
        *at_record(uc, AFTER_FPSIMD * 2) = (struct record_head){0, 0};
        break;
    case 9: // a record that is accepted and ignored (ESR), then the end
        *next = (struct record_head){ESR_MAGIC, 16};
        *at_record(uc, AFTER_FPSIMD + 16) = (struct record_head){0, 0};
        break;
    case 10: // a processor state outside a user's (the AArch32 bit)
        uc->uc_mcontext.pstate |= 0x10;
        break;
    case 11: // the vector unit's status and control changed
        *(uint32_t *)((char *)fpsimd + 8) = 0x1;
        *(uint32_t *)((char *)fpsimd + 12) = 1u << 24;
        break;
    case 13: // the vector record shortened to 16 bytes, on the boundary; what follows reads as
             // the end (the status and control are 0)
        fpsimd->size = 16;
        break;
    case 14: // a record of no size
        *next = (struct record_head){ESR_MAGIC, 0};
        break;
    case 12: { // the mask: SIGUSR2, SIGKILL and SIGSTOP added
        sigaddset(&uc->uc_sigmask, SIGUSR2);
        unsigned long *word = (unsigned long *)&uc->uc_sigmask;
        *word |= (1UL << (SIGKILL - 1)) | (1UL << (SIGSTOP - 1));
        break;
    }
    }
}

static void run(const char *label, int which) {
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        change = which;
        struct sigaction action = {0};
        action.sa_sigaction = edit;
        action.sa_flags = SA_SIGINFO;
        sigaction(SIGUSR1, &action, 0);
        uint64_t fpsr, fpcr;
        __asm__ volatile("msr fpsr, xzr\n"
                         "mrs x9, fpcr\n"
                         "bic x9, x9, #(1 << 24)\n"
                         "msr fpcr, x9\n"
                         "mov x8, %[kill]\n"
                         "mov x0, %[pid]\n"
                         "mov x1, %[signal]\n"
                         "svc #0\n"
                         "mrs %[fpsr], fpsr\n"
                         "mrs %[fpcr], fpcr\n"
                         : [fpsr] "=&r"(fpsr), [fpcr] "=&r"(fpcr)
                         : [kill] "i"(SYS_kill), [pid] "r"((long)getpid()), [signal] "i"(SIGUSR1)
                         : "x0", "x1", "x8", "x9", "memory");
        sigset_t now;
        sigprocmask(SIG_BLOCK, 0, &now);
        unsigned long mask;
        memcpy(&mask, &now, sizeof mask);
        char text[160];
        int length = snprintf(text, sizeof text,
                              "%s: returned; fpsr %llx fpcr FZ %llu; mask %lx\n", label,
                              (unsigned long long)fpsr, (unsigned long long)(fpcr >> 24) & 1,
                              mask);
        write(1, text, length);
        _exit(0);
    }
    int status = 0;
    waitpid(child, &status, 0);
    if (WIFSIGNALED(status))
        printf("%s: killed by %d\n", label, WTERMSIG(status));
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    run("unchanged", 0);
    run("the vector record's size wrong", 1);
    run("an unknown record", 2);
    run("a record leaving the next off a 16 byte boundary", 3);
    run("a record smaller than its header", 4);
    run("a record past the area", 5);
    run("records filling the area with no end", 6);
    run("an end with a size", 7);
    run("the vectors twice", 8);
    run("an ESR record, then the end", 9);
    run("the AArch32 bit in the processor state", 10);
    run("the vector unit's status and control changed", 11);
    run("SIGUSR2, SIGKILL and SIGSTOP added to the mask", 12);
    run("the vector record shortened to 16 bytes", 13);
    run("a record of no size", 14);
    return 0;
}
