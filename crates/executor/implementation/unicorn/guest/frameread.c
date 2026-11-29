// What a handler's frame holds, field by field: uc_flags, uc_link and uc_stack (on an alternate
// stack, one set with SS_AUTODISARM, and with none); the interrupted registers, sp, pc and
// pstate's flags; the mask; the FPSIMD record (magic, size, fpsr, fpcr, a vector register); a
// fault's address, its ESR record's class and the end of the records (records of features the
// described machine lacks left out); the frame record (x29, x30) the handler's caller frame
// points at; where a handler returns, with and without SA_RESTORER; a plain handler's x1 and x2;
// a fault's forced signal no longer forced once taken; the condition flags after a handler, kept
// or set by it; and a frame for a stack pointer at the alternate stack's base.
#define _GNU_SOURCE
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/auxv.h>
#include <sys/syscall.h>
#include <ucontext.h>
#include <unistd.h>

#define FPSIMD_MAGIC 0x46508001u
#define ESR_MAGIC 0x45535201u

struct record_head {
    uint32_t magic;
    uint32_t size;
};

static char alternate[65536] __attribute__((aligned(16)));
static volatile int on_alternate;

// What the handler copied of its frame.
static ucontext_t seen;
static uint64_t seen_record[2];
static volatile int records_ok;
static volatile uint32_t fpsimd_size, fpsr_seen, fpcr_seen;
static volatile uint64_t v8_seen;
static volatile uint32_t esr_class;
static volatile int esr_present;
static struct record_head after_esr;

// How far below the frame record the frame's siginfo starts, as an SA_SIGINFO handler sees it.
static volatile long info_below_record;

// The alternate stack's flags as the handler sees them.
static volatile int altstack_flags_inside;

// Whether the handler gives the interrupted code new condition flags (N and V).
static volatile int handler_sets_flags;

// Whether the handler's frame lies on the alternate stack.
static volatile int frame_on_alternate;

static void take(int signal, siginfo_t *info, void *context) {
    (void)signal;
    ucontext_t *uc = context;
    memcpy(&seen, uc, sizeof seen);
    frame_on_alternate = (char *)uc >= alternate && (char *)uc < alternate + sizeof alternate;
    if (handler_sets_flags)
        uc->uc_mcontext.pstate = (uc->uc_mcontext.pstate & ~0xf0000000ULL) | 0x90000000ULL;
    stack_t now;
    sigaltstack(0, &now);
    altstack_flags_inside = now.ss_flags;
    uint64_t *caller = __builtin_frame_address(1);
    info_below_record = (char *)caller - (char *)info;
    seen_record[0] = caller ? caller[0] : 0;
    seen_record[1] = caller ? caller[1] : 0;
    char *at = (char *)uc->uc_mcontext.__reserved;
    struct record_head *head = (struct record_head *)at;
    records_ok = head->magic == FPSIMD_MAGIC;
    fpsimd_size = head->size;
    fpsr_seen = *(uint32_t *)(at + 8);
    fpcr_seen = *(uint32_t *)(at + 12);
    memcpy((void *)&v8_seen, at + 16 + 8 * 16, 8);
    esr_present = 0;
    for (char *next = at; ((struct record_head *)next)->magic != 0;
         next += ((struct record_head *)next)->size) {
        struct record_head *record = (struct record_head *)next;
        if (record->magic == ESR_MAGIC) {
            esr_present = 1;
            esr_class = (uint32_t)(*(uint64_t *)(next + 8) >> 26);
            // What ends the records after it, past the records of features the described
            // machine lacks and the reference's CPU has (SVE, TPIDR2, ZA, ZT, FPMR, POE).
            char *end = next + record->size;
            for (int skipped = 0; skipped < 8; skipped++) {
                struct record_head *after = (struct record_head *)end;
                int optional = after->magic == 0x53564501 || after->magic == 0x54504902 ||
                               after->magic == 0x54366345 || after->magic == 0x5a544e01 ||
                               after->magic == 0x46504d52 || after->magic == 0x504f4501;
                if (!optional || after->size < 8 || after->size > 8192)
                    break;
                end += after->size;
            }
            after_esr = *(struct record_head *)end;
        }
        if (record->size == 0)
            break;
    }
}

// The condition flags once the handler has returned, read right after the svc.
static uint64_t flags_after;

// Sends SIGUSR1 to itself with x19 to x21 and d8 holding known values, fpcr's FZ bit set and the
// condition flags Z and C; the handler records the frame. Returns the address after the svc.
static uint64_t raise_known(void) {
    uint64_t after, flags;
    __asm__ volatile("mrs x9, fpcr\n"
                     "orr x10, x9, #(1 << 24)\n"
                     "msr fpcr, x10\n"
                     "mov x19, #0x1919\n"
                     "mov x20, #0x2020\n"
                     "mov x21, #0x2121\n"
                     "mov x10, #0x0808\n"
                     "fmov d8, x10\n"
                     "mov x8, %[kill]\n"
                     "mov x0, %[pid]\n"
                     "mov x1, %[signal]\n"
                     "mov x11, #0x60000000\n"
                     "msr nzcv, x11\n"
                     "svc #0\n"
                     "1: adr %[after], 1b\n"
                     "mrs %[flags], nzcv\n"
                     "msr fpcr, x9\n"
                     : [after] "=&r"(after), [flags] "=&r"(flags)
                     : [kill] "i"(SYS_kill), [pid] "r"((long)getpid()), [signal] "i"(SIGUSR1)
                     : "x0", "x1", "x8", "x9", "x10", "x11", "x19", "x20", "x21", "d8", "cc",
                       "memory");
    flags_after = flags;
    return after;
}

static void report(const char *label, uint64_t after) {
    printf("%s: flags %lu link %d stack on the alternate %d flags %x size matches %d\n", label,
           seen.uc_flags, seen.uc_link != 0, seen.uc_stack.ss_sp == alternate,
           seen.uc_stack.ss_flags, seen.uc_stack.ss_size == sizeof alternate);
    printf("  x19 %llx x20 %llx x21 %llx pc after the svc %d sp below 16 %d pstate NZCV %llx\n",
           (unsigned long long)seen.uc_mcontext.regs[19],
           (unsigned long long)seen.uc_mcontext.regs[20],
           (unsigned long long)seen.uc_mcontext.regs[21], seen.uc_mcontext.pc == after,
           (seen.uc_mcontext.sp & 15) == 0, (unsigned long long)(seen.uc_mcontext.pstate >> 28));
    printf("  sigaltstack inside the handler: flags %x, the frame on it %d\n",
           altstack_flags_inside, frame_on_alternate);
    printf("  condition flags after the handler %llx\n", (unsigned long long)(flags_after >> 28));
    printf("  mask has SIGUSR2 %d, SIGUSR1 %d\n", sigismember(&seen.uc_sigmask, SIGUSR2),
           sigismember(&seen.uc_sigmask, SIGUSR1));
    printf("  fpsimd %d size %u fpsr %x fpcr FZ %d d8 %llx\n", records_ok, fpsimd_size, fpsr_seen,
           (fpcr_seen >> 24) & 1, (unsigned long long)v8_seen);
    printf("  frame record: fp is the context's x29 %d, lr is the context's x30 %d\n",
           seen_record[0] == seen.uc_mcontext.regs[29], seen_record[1] == seen.uc_mcontext.regs[30]);
}

// A plain handler's x1 and x2 as it starts: the interrupted context's, as only SA_SIGINFO sets
// them.
uint64_t entry_x1, entry_x2;
void plain_entry(int);
__asm__(".text\n"
        ".global plain_entry\n"
        "plain_entry:\n"
        "    adrp x9, entry_x1\n"
        "    str x1, [x9, :lo12:entry_x1]\n"
        "    adrp x9, entry_x2\n"
        "    str x2, [x9, :lo12:entry_x2]\n"
        "    ret\n");

// Sends SIGUSR1 to itself with x2 holding a known value (x1 holds the signal's number).
static void raise_with_x2(void) {
    __asm__ volatile("mov x8, %[kill]\n"
                     "mov x0, %[pid]\n"
                     "mov x1, %[signal]\n"
                     "mov x2, #0x2222\n"
                     "svc #0\n"
                     :
                     : [kill] "i"(SYS_kill), [pid] "r"((long)getpid()), [signal] "i"(SIGUSR1)
                     : "x0", "x1", "x2", "x8", "memory");
}

// Sends SIGUSR1 to itself with its stack pointer at `sp` for the call.
static void raise_at_sp(void *sp) {
    __asm__ volatile("mov x12, sp\n"
                     "mov sp, %[sp]\n"
                     "mov x8, %[kill]\n"
                     "mov x0, %[pid]\n"
                     "mov x1, %[signal]\n"
                     "svc #0\n"
                     "mov sp, x12\n"
                     :
                     : [sp] "r"(sp), [kill] "i"(SYS_kill), [pid] "r"((long)getpid()),
                       [signal] "i"(SIGUSR1)
                     : "x0", "x1", "x8", "x12", "memory");
}

// A handler without SA_SIGINFO: the first word where the frame's siginfo would be.
static volatile uint32_t plain_info_word;
static void take_plain(int signal) {
    (void)signal;
    char *record = __builtin_frame_address(1);
    memcpy((void *)&plain_info_word, record - info_below_record, 4);
}

// A restorer of the program's own, as SA_RESTORER names one: rt_sigreturn.
void own_restorer(void);
__asm__(".text\n"
        ".global own_restorer\n"
        "own_restorer:\n"
        "    mov x8, #139\n"
        "    svc #0\n");

// The kernel's sigaction, which the C library would give its own restorer.
struct kernel_sigaction {
    void (*handler)(int);
    unsigned long flags;
    void (*restorer)(void);
    unsigned long mask;
};

static volatile uint64_t returns_to;
static void take_return(int signal) {
    (void)signal;
    returns_to = (uint64_t)__builtin_return_address(0);
}

// Where a handler returns: the restorer given with SA_RESTORER, else the vDSO's trampoline.
static void restorers(void) {
    uint64_t vdso = getauxval(AT_SYSINFO_EHDR);
    struct kernel_sigaction with = {take_return, 0x04000000UL, own_restorer, 0};
    syscall(SYS_rt_sigaction, SIGUSR2, &with, 0, 8);
    raise(SIGUSR2);
    printf("with SA_RESTORER: returns to its restorer %d\n", returns_to == (uint64_t)own_restorer);
    struct kernel_sigaction without = {take_return, 0, 0, 0};
    syscall(SYS_rt_sigaction, SIGUSR2, &without, 0, 8);
    raise(SIGUSR2);
    printf("without: returns into the vDSO %d\n", returns_to >= vdso && returns_to < vdso + 0x4000);
    struct kernel_sigaction reset = {SIG_DFL, 0, 0, 0};
    syscall(SYS_rt_sigaction, SIGUSR2, &reset, 0, 8);
}

static void take_fault(int signal, siginfo_t *info, void *context) {
    take(signal, info, context);
    ucontext_t *uc = context;
    uc->uc_mcontext.pc += 4;
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    struct sigaction action = {0};
    action.sa_sigaction = take;
    action.sa_flags = SA_SIGINFO;
    sigaction(SIGUSR1, &action, 0);
    sigset_t usr2;
    sigemptyset(&usr2);
    sigaddset(&usr2, SIGUSR2);
    sigprocmask(SIG_BLOCK, &usr2, 0);

    uint64_t after = raise_known();
    report("no alternate stack", after);
    handler_sets_flags = 1;
    raise_known();
    handler_sets_flags = 0;
    printf("a handler that sets N and V: condition flags after it %llx\n",
           (unsigned long long)(flags_after >> 28));
    sigprocmask(SIG_UNBLOCK, &usr2, 0);
    restorers();
    sigprocmask(SIG_BLOCK, &usr2, 0);

    stack_t given = {.ss_sp = alternate, .ss_size = sizeof alternate, .ss_flags = 0};
    sigaltstack(&given, 0);
    after = raise_known();
    report("an alternate stack, the handler without SA_ONSTACK", after);
    action.sa_flags = SA_SIGINFO | SA_ONSTACK;
    sigaction(SIGUSR1, &action, 0);
    after = raise_known();
    report("on the alternate stack", after);

    // The stack pointer at the alternate stack's base: not on it, so the frame goes at its top.
    frame_on_alternate = -1;
    raise_at_sp(alternate);
    printf("with the stack pointer at the alternate stack's base: the frame on it %d\n",
           frame_on_alternate);

    // A stack set with SS_AUTODISARM: the frame keeps the flags it was set with.
    stack_t disarming = {
        .ss_sp = alternate, .ss_size = sizeof alternate, .ss_flags = SS_AUTODISARM};
    sigaltstack(&disarming, 0);
    after = raise_known();
    report("on an alternate stack set with SS_AUTODISARM", after);

    // A handler without SA_SIGINFO on a stack filled with a pattern: the siginfo is not written.
    stack_t off = {.ss_flags = SS_DISABLE};
    sigaltstack(&off, 0);
    memset(alternate, 0xaa, sizeof alternate);
    sigaltstack(&given, 0);
    struct sigaction plain = {0};
    plain.sa_handler = take_plain;
    plain.sa_flags = SA_ONSTACK;
    sigaction(SIGUSR1, &plain, 0);
    raise_known();
    printf("a handler without SA_SIGINFO: the siginfo's first word %x\n", plain_info_word);
    struct sigaction entry = {0};
    entry.sa_handler = plain_entry;
    sigaction(SIGUSR1, &entry, 0);
    raise_with_x2();
    printf("a plain handler starts with x1 %llx x2 %llx\n", (unsigned long long)entry_x1,
           (unsigned long long)entry_x2);

    // A fault, its handler on the stack filled with the pattern: the records end after the ESR.
    sigaltstack(&off, 0);
    memset(alternate, 0xaa, sizeof alternate);
    sigaltstack(&given, 0);
    struct sigaction fault = {0};
    fault.sa_sigaction = take_fault;
    fault.sa_flags = SA_SIGINFO | SA_ONSTACK;
    sigaction(SIGSEGV, &fault, 0);
    *(volatile int *)0x1230 = 1;
    printf("a fault: address %llx esr record %d class %x, the records end with magic %x size %x\n",
           (unsigned long long)seen.uc_mcontext.fault_address, esr_present, esr_class,
           after_esr.magic, after_esr.size);
    // The fault's signal was forced; once taken it is not: the first process ignores a SIGSEGV
    // sent by kill with no handler, as it ignores any signal it does not handle. Blocked, the
    // signal is kept until it is unblocked and taken.
    signal(SIGSEGV, SIG_DFL);
    sigset_t segv;
    sigemptyset(&segv);
    sigaddset(&segv, SIGSEGV);
    sigprocmask(SIG_BLOCK, &segv, 0);
    kill(getpid(), SIGSEGV);
    sigprocmask(SIG_UNBLOCK, &segv, 0);
    printf("the first process %d after a SIGSEGV from kill: still here\n", getpid() == 1);
    return 0;
}
