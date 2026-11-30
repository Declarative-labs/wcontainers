// Every classic BPF code a seccomp filter may hold, by what it computes: each program, in a child of
// its own, acts on getppid only, works out a value in A and answers SECCOMP_RET_ERRNO with A's low
// twelve bits, so the call's errno shows the value. The loads (of an argument, of the data's size,
// of constants, of scratch memory), the stores, the moves between A and X, each arithmetic code with
// a constant and with X, each jump with a constant and with X, taken and not, and the two returns,
// among them an errno that is one of the kernel's restart answers.
// Then programs Linux refuses (EINVAL from seccomp): the codes classic BPF has and seccomp does not
// take, a load the data does not hold, scratch memory read before it is written or out of range,
// a division by a constant zero, a jump past the end, and a last code that is not a return.
#define _GNU_SOURCE
#include <errno.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

#define NR offsetof(struct seccomp_data, nr)
#define ARG0 offsetof(struct seccomp_data, args)
#define STMT(code, k) ((struct sock_filter)BPF_STMT(code, k))
#define JUMP(code, k, jt, jf) ((struct sock_filter)BPF_JUMP(code, k, jt, jf))
#define MAX 32

// The program's head: anything but getppid is allowed.
#define HEAD                                                                                       \
    STMT(BPF_LD | BPF_W | BPF_ABS, NR), JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_getppid, 1, 0),        \
        STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW)

// The program's tail: A's low twelve bits as the errno.
#define TAIL                                                                                       \
    STMT(BPF_ALU | BPF_AND | BPF_K, 0xfff), STMT(BPF_ALU | BPF_OR | BPF_K, SECCOMP_RET_ERRNO),     \
        STMT(BPF_RET | BPF_A, 0)

// Installs `body` between the head and the tail in a child, which calls getppid with first
// argument 0x123 and prints the install's answer and the call's errno.
static void run(const char *label, const struct sock_filter *body, int length, int whole) {
    struct sock_filter program[MAX] = {HEAD};
    int at = 3;
    if (whole)
        at = 0;
    memcpy(program + at, body, length * sizeof *body);
    at += length;
    if (!whole) {
        struct sock_filter tail[] = {TAIL};
        memcpy(program + at, tail, sizeof tail);
        at += 3;
    }
    fflush(stdout);
    pid_t child = fork();
    if (child == 0) {
        prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0);
        struct sock_fprog fprog = {at, program};
        errno = 0;
        long installed = syscall(SYS_seccomp, SECCOMP_SET_MODE_FILTER, 0, &fprog);
        int install_errno = installed < 0 ? errno : 0;
        errno = 0;
        long answer = installed < 0 ? 0 : syscall(SYS_getppid, 0x123, 0, 0, 0, 0, 0);
        char text[128];
        int size = snprintf(text, sizeof text, "%s: install errno %d, call errno %d\n", label,
                            install_errno, answer < 0 ? errno : 0);
        write(1, text, size);
        _exit(0);
    }
    int status = 0;
    waitpid(child, &status, 0);
    if (!WIFEXITED(status))
        printf("%s: the child ended with status %#x\n", label, status);
}

#define RUN(label, ...)                                                                            \
    do {                                                                                           \
        struct sock_filter body[] = {__VA_ARGS__};                                                 \
        run(label, body, sizeof body / sizeof body[0], 0);                                         \
    } while (0)

#define WHOLE(label, ...)                                                                          \
    do {                                                                                           \
        struct sock_filter body[] = {__VA_ARGS__};                                                 \
        run(label, body, sizeof body / sizeof body[0], 1);                                         \
    } while (0)

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    // Loads and stores.
    RUN("ld w abs of the first argument", STMT(BPF_LD | BPF_W | BPF_ABS, ARG0));
    RUN("ld w len", STMT(BPF_LD | BPF_W | BPF_LEN, 0));
    RUN("ldx w len", STMT(BPF_LD | BPF_IMM, 0), STMT(BPF_LDX | BPF_W | BPF_LEN, 0),
        STMT(BPF_MISC | BPF_TXA, 0));
    RUN("ld imm", STMT(BPF_LD | BPF_IMM, 0x456));
    RUN("ldx imm", STMT(BPF_LD | BPF_IMM, 0), STMT(BPF_LDX | BPF_IMM, 0x321),
        STMT(BPF_MISC | BPF_TXA, 0));
    RUN("st then ld mem", STMT(BPF_LD | BPF_IMM, 7), STMT(BPF_ST, 3), STMT(BPF_LD | BPF_IMM, 0),
        STMT(BPF_LD | BPF_MEM, 3));
    RUN("stx then ldx mem", STMT(BPF_LDX | BPF_IMM, 9), STMT(BPF_STX, 5),
        STMT(BPF_LDX | BPF_IMM, 0), STMT(BPF_LDX | BPF_MEM, 5), STMT(BPF_MISC | BPF_TXA, 0));
    RUN("tax", STMT(BPF_LD | BPF_IMM, 11), STMT(BPF_MISC | BPF_TAX, 0), STMT(BPF_LD | BPF_IMM, 0),
        STMT(BPF_MISC | BPF_TXA, 0));
    // Arithmetic, 100 and 7.
    static const struct {
        const char *name;
        unsigned code;
    } operations[] = {{"add", BPF_ADD}, {"sub", BPF_SUB}, {"mul", BPF_MUL}, {"div", BPF_DIV},
                      {"or", BPF_OR},   {"and", BPF_AND}, {"xor", BPF_XOR}, {"lsh", BPF_LSH},
                      {"rsh", BPF_RSH}};
    char label[64];
    for (unsigned i = 0; i < sizeof operations / sizeof operations[0]; i++) {
        snprintf(label, sizeof label, "alu %s k", operations[i].name);
        RUN(label, STMT(BPF_LD | BPF_IMM, 100), STMT(BPF_ALU | operations[i].code | BPF_K, 7));
        snprintf(label, sizeof label, "alu %s x", operations[i].name);
        RUN(label, STMT(BPF_LD | BPF_IMM, 100), STMT(BPF_LDX | BPF_IMM, 7),
            STMT(BPF_ALU | operations[i].code | BPF_X, 0));
    }
    RUN("alu neg", STMT(BPF_LD | BPF_IMM, 100), STMT(BPF_ALU | BPF_NEG, 0));
    // Jumps: A is 5; taken gives 1, not taken 2.
    static const struct {
        const char *name;
        unsigned code;
        unsigned taken, not_taken;
    } tests[] = {{"jeq", BPF_JEQ, 5, 6}, {"jgt", BPF_JGT, 4, 5}, {"jge", BPF_JGE, 5, 6},
                 {"jset", BPF_JSET, 4, 2}};
    for (unsigned i = 0; i < sizeof tests / sizeof tests[0]; i++) {
        for (int taken = 0; taken < 2; taken++) {
            unsigned k = taken ? tests[i].taken : tests[i].not_taken;
            snprintf(label, sizeof label, "%s k %s", tests[i].name, taken ? "taken" : "not taken");
            RUN(label, STMT(BPF_LD | BPF_IMM, 5), JUMP(BPF_JMP | tests[i].code | BPF_K, k, 0, 2),
                STMT(BPF_LD | BPF_IMM, 1), STMT(BPF_JMP | BPF_JA, 1), STMT(BPF_LD | BPF_IMM, 2));
            snprintf(label, sizeof label, "%s x %s", tests[i].name, taken ? "taken" : "not taken");
            RUN(label, STMT(BPF_LD | BPF_IMM, 5), STMT(BPF_LDX | BPF_IMM, k),
                JUMP(BPF_JMP | tests[i].code | BPF_X, 0, 0, 2), STMT(BPF_LD | BPF_IMM, 1),
                STMT(BPF_JMP | BPF_JA, 1), STMT(BPF_LD | BPF_IMM, 2));
        }
    }
    RUN("ja", STMT(BPF_LD | BPF_IMM, 1), STMT(BPF_JMP | BPF_JA, 1), STMT(BPF_LD | BPF_IMM, 2));
    // The returns.
    WHOLE("ret k", STMT(BPF_LD | BPF_W | BPF_ABS, NR),
          JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_getppid, 1, 0), STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
          STMT(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | 0x77));
    WHOLE("ret a", STMT(BPF_LD | BPF_W | BPF_ABS, NR),
          JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_getppid, 1, 0), STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW),
          STMT(BPF_LD | BPF_IMM, SECCOMP_RET_ERRNO | 0x78), STMT(BPF_RET | BPF_A, 0));
    // The kernel's own restart answers (512 to 516), given by a filter with no signal pending: the
    // call answers them as they are.
    for (unsigned answer = 512; answer <= 516; answer++) {
        snprintf(label, sizeof label, "ret errno %u", answer);
        WHOLE(label, STMT(BPF_LD | BPF_W | BPF_ABS, NR),
              JUMP(BPF_JMP | BPF_JEQ | BPF_K, SYS_getppid, 1, 0),
              STMT(BPF_RET | BPF_K, SECCOMP_RET_ALLOW), STMT(BPF_RET | BPF_K, SECCOMP_RET_ERRNO | answer));
    }
    // Refused.
    RUN("alu mod k", STMT(BPF_LD | BPF_IMM, 100), STMT(BPF_ALU | BPF_MOD | BPF_K, 7));
    RUN("ld h abs", STMT(BPF_LD | BPF_H | BPF_ABS, ARG0));
    RUN("ld b abs", STMT(BPF_LD | BPF_B | BPF_ABS, ARG0));
    RUN("ld w ind", STMT(BPF_LDX | BPF_IMM, 0), STMT(BPF_LD | BPF_W | BPF_IND, ARG0));
    RUN("ldx b msh", STMT(BPF_LDX | BPF_B | BPF_MSH, ARG0), STMT(BPF_MISC | BPF_TXA, 0));
    RUN("ld w abs off a word", STMT(BPF_LD | BPF_W | BPF_ABS, ARG0 + 2));
    RUN("ld w abs past the data", STMT(BPF_LD | BPF_W | BPF_ABS, sizeof(struct seccomp_data)));
    RUN("ld mem never written", STMT(BPF_LD | BPF_MEM, 2));
    RUN("ldx mem never written", STMT(BPF_LDX | BPF_MEM, 2), STMT(BPF_MISC | BPF_TXA, 0));
    RUN("st out of range", STMT(BPF_ST, BPF_MEMWORDS));
    RUN("stx out of range", STMT(BPF_STX, BPF_MEMWORDS));
    RUN("ld mem out of range", STMT(BPF_ST, 0), STMT(BPF_LD | BPF_MEM, BPF_MEMWORDS));
    RUN("alu div k zero", STMT(BPF_LD | BPF_IMM, 100), STMT(BPF_ALU | BPF_DIV | BPF_K, 0));
    RUN("ja past the end", STMT(BPF_JMP | BPF_JA, 9));
    RUN("jeq past the end", JUMP(BPF_JMP | BPF_JEQ | BPF_K, 0, 9, 0));
    WHOLE("no return at the end", STMT(BPF_LD | BPF_IMM, 0));
    return 0;
}
