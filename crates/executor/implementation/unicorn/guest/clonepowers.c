// clone with each namespace flag, alone and together with CLONE_NEWUSER: what it answers; then, as
// a user drawn at random (whom nothing else on the host counts) over its RLIMIT_NPROC of 1, a fork,
// CLONE_NEWUSER and another namespace flag. The harness runs it with and without CAP_SYS_ADMIN,
// with and without the seccomp profile, which refuses the flags before Linux sees them in a
// container made without CAP_SYS_ADMIN. A child the call makes ends at once with 4; it prints
// nothing, as a namespace it is in would show in what it printed.
#define _GNU_SOURCE
#include <errno.h>
#include <sched.h>
#include <signal.h>
#include <stdio.h>
#include <sys/random.h>
#include <sys/resource.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

static const char *name(int error) {
    switch (error) {
    case EINVAL: return "EINVAL";
    case EPERM: return "EPERM";
    case EACCES: return "EACCES";
    case EAGAIN: return "EAGAIN";
    case ENOSPC: return "ENOSPC";
    default: return "other";
    }
}

static void try_clone(const char *label, long flags) {
    long pid = syscall(SYS_clone, flags | SIGCHLD, 0, 0, 0, 0);
    if (pid == 0)
        _exit(4);
    if (pid < 0) {
        printf("%s: %s\n", label, name(errno));
        return;
    }
    int status = 0;
    waitpid(pid, &status, 0);
    printf("%s: child exited %d\n", label, WIFEXITED(status) ? WEXITSTATUS(status) : -1);
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    static const struct {
        const char *label;
        long flag;
    } namespaces[] = {
        {"CLONE_NEWNS", CLONE_NEWNS},     {"CLONE_NEWUTS", CLONE_NEWUTS},
        {"CLONE_NEWIPC", CLONE_NEWIPC},   {"CLONE_NEWPID", CLONE_NEWPID},
        {"CLONE_NEWNET", CLONE_NEWNET},   {"CLONE_NEWCGROUP", CLONE_NEWCGROUP},
    };
    char label[64];
    for (unsigned i = 0; i < sizeof namespaces / sizeof namespaces[0]; i++)
        try_clone(namespaces[i].label, namespaces[i].flag);
    try_clone("CLONE_NEWUSER", CLONE_NEWUSER);
    for (unsigned i = 0; i < sizeof namespaces / sizeof namespaces[0]; i++) {
        snprintf(label, sizeof label, "CLONE_NEWUSER with %s", namespaces[i].label);
        try_clone(label, CLONE_NEWUSER | namespaces[i].flag);
    }
    try_clone("CLONE_NEWUTS with CLONE_NEWNET", CLONE_NEWUTS | CLONE_NEWNET);
    // The flag refusals come before the powers: CLONE_FS with a new user namespace.
    try_clone("CLONE_NEWUSER with CLONE_FS", CLONE_NEWUSER | CLONE_FS);
    // Each flag with CLONE_SIGHAND but not CLONE_VM, which Linux refuses with EINVAL; a seccomp
    // profile that refuses the flag answers first.
    for (unsigned i = 0; i < sizeof namespaces / sizeof namespaces[0]; i++) {
        snprintf(label, sizeof label, "%s with CLONE_SIGHAND alone", namespaces[i].label);
        try_clone(label, namespaces[i].flag | CLONE_SIGHAND);
    }
    try_clone("CLONE_NEWUSER with CLONE_SIGHAND alone", CLONE_NEWUSER | CLONE_SIGHAND);

    // Over the process limit: the user namespace's refusal comes first.
    unsigned int drawn = 0;
    if (getrandom(&drawn, sizeof drawn, 0) != sizeof drawn)
        return 1;
    uid_t user = 100000 + drawn % 1000000000;
    struct rlimit one = {1, 1};
    if (setrlimit(RLIMIT_NPROC, &one) || setresgid(user, user, user) ||
        setresuid(user, user, user)) {
        printf("could not change user\n");
        return 1;
    }
    try_clone("over the process limit, a fork", 0);
    try_clone("over the process limit, CLONE_NEWUSER", CLONE_NEWUSER);
    try_clone("over the process limit, CLONE_NEWUTS", CLONE_NEWUTS);
    return 0;
}
