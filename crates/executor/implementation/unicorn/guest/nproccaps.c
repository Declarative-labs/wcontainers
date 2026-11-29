// RLIMIT_NPROC holds a user other than root at its limit, unless the caller has CAP_SYS_RESOURCE
// or CAP_SYS_ADMIN in effect (copy_process). Run as root with one power added: the program keeps
// its powers across a change to user 1000, sets its process limit to 0, and forks with each power
// it holds in effect alone, then with none in effect.
#define _GNU_SOURCE
#include <errno.h>
#include <linux/capability.h>
#include <stdio.h>
#include <sys/prctl.h>
#include <sys/resource.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

static unsigned long long permitted(void) {
    struct __user_cap_header_struct header = {_LINUX_CAPABILITY_VERSION_3, 0};
    struct __user_cap_data_struct data[2] = {{0}};
    syscall(SYS_capget, &header, data);
    return data[0].permitted | (unsigned long long)data[1].permitted << 32;
}

static long set_effective(unsigned long long effective, unsigned long long allowed) {
    struct __user_cap_header_struct header = {_LINUX_CAPABILITY_VERSION_3, 0};
    struct __user_cap_data_struct data[2] = {{0}};
    data[0].effective = (unsigned)effective;
    data[1].effective = (unsigned)(effective >> 32);
    data[0].permitted = (unsigned)allowed;
    data[1].permitted = (unsigned)(allowed >> 32);
    return syscall(SYS_capset, &header, data);
}

static void try_fork(const char *label) {
    pid_t child = fork();
    if (child == 0)
        _exit(0);
    if (child < 0) {
        printf("%s: %s\n", label, errno == EAGAIN ? "EAGAIN" : "other");
        return;
    }
    waitpid(child, 0, 0);
    printf("%s: made a child\n", label);
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    if (prctl(PR_SET_KEEPCAPS, 1) || setresuid(1000, 1000, 1000)) {
        printf("could not become user 1000\n");
        return 1;
    }
    unsigned long long allowed = permitted();
    struct rlimit none = {0, 0};
    setrlimit(RLIMIT_NPROC, &none);
    static const struct {
        const char *name;
        int power;
    } powers[] = {
        {"CAP_SYS_RESOURCE", CAP_SYS_RESOURCE},
        {"CAP_SYS_ADMIN", CAP_SYS_ADMIN},
        {"CAP_NET_ADMIN", CAP_NET_ADMIN},
    };
    char label[64];
    for (unsigned i = 0; i < sizeof powers / sizeof powers[0]; i++) {
        unsigned long long bit = 1ull << powers[i].power;
        if (!(allowed & bit)) {
            printf("%s not held\n", powers[i].name);
            continue;
        }
        set_effective(bit, allowed);
        snprintf(label, sizeof label, "with %s in effect", powers[i].name);
        try_fork(label);
    }
    set_effective(0, allowed);
    try_fork("with no power in effect");
    return 0;
}
