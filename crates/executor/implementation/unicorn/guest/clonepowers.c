// clone with each namespace flag, alone and together with CLONE_NEWUSER: what it answers. The
// harness runs it with and without CAP_SYS_ADMIN, both sides without the seccomp filter, which
// would refuse the flags before Linux sees them. A child the call makes ends at once with 4; it
// prints nothing, as a namespace it is in would show in what it printed.
#define _GNU_SOURCE
#include <errno.h>
#include <sched.h>
#include <signal.h>
#include <stdio.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

static const char *name(int error) {
    switch (error) {
    case EINVAL: return "EINVAL";
    case EPERM: return "EPERM";
    case EACCES: return "EACCES";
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
    return 0;
}
