// Who an open file's owner signal reaches (`sigio_perm`, `send_sigio`): a process that set itself
// up with given user ids names another as the owner of a pipe it made with O_ASYNC, then writes
// to it. The named process blocks SIGIO and, once told, says whether one is pending. The namer's
// real and effective users against the target's real and saved ones; then an owner that is a
// process group, with a process of another group and the parent watching too.
#define _GNU_SOURCE
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <sys/wait.h>
#include <unistd.h>

// A process that blocks SIGIO, takes the ids given (if any), says it is ready, waits to be told and
// writes whether SIGIO is pending.
static pid_t target(uid_t uid, uid_t suid, int own_group, int ready[2], int go[2], int report[2]) {
    pid_t child = fork();
    if (child == 0) {
        sigset_t io;
        sigemptyset(&io);
        sigaddset(&io, SIGIO);
        sigprocmask(SIG_BLOCK, &io, 0);
        if (own_group)
            setpgid(0, 0);
        if (uid != (uid_t)-1 && setresuid(uid, uid, suid) != 0)
            _exit(1);
        write(ready[1], "r", 1);
        char byte;
        read(go[0], &byte, 1);
        sigset_t pending;
        sigpending(&pending);
        char answer = sigismember(&pending, SIGIO) ? '1' : '0';
        write(report[1], &answer, 1);
        _exit(0);
    }
    char byte;
    read(ready[0], &byte, 1);
    return child;
}

// A process with real user `uid` and effective `euid` names `owner` (a pid, or a negative group)
// as the owner of an O_ASYNC pipe and writes to it.
static void name_and_write(uid_t uid, uid_t euid, pid_t owner) {
    pid_t namer = fork();
    if (namer == 0) {
        if (setresuid(uid, euid, euid) != 0)
            _exit(1);
        int pipes[2];
        pipe(pipes);
        fcntl(pipes[0], F_SETOWN, owner);
        fcntl(pipes[0], F_SETFL, fcntl(pipes[0], F_GETFL) | O_ASYNC);
        write(pipes[1], "x", 1);
        _exit(0);
    }
    waitpid(namer, 0, 0);
}

static char tell(pid_t child, int go[2], int report[2]) {
    write(go[1], "g", 1);
    char answer = '?';
    read(report[0], &answer, 1);
    waitpid(child, 0, 0);
    return answer;
}

static void by_users(const char *label, uid_t uid, uid_t euid, uid_t target_uid,
                     uid_t target_suid) {
    int ready[2], go[2], report[2];
    pipe(ready);
    pipe(go);
    pipe(report);
    fflush(stdout);
    pid_t child = target(target_uid, target_suid, 0, ready, go, report);
    name_and_write(uid, euid, child);
    printf("%s: SIGIO pending %c\n", label, tell(child, go, report));
    close(ready[0]), close(ready[1]), close(go[0]), close(go[1]), close(report[0]), close(report[1]);
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    by_users("named by root, target user 2000", 0, 0, 2000, 2000);
    by_users("named by user 1000, target user 2000", 1000, 1000, 2000, 2000);
    by_users("named by user 2000, target user 2000", 2000, 2000, 2000, 2000);
    by_users("named by real user 2000 as 1000, target user 2000", 2000, 1000, 2000, 2000);
    by_users("named by user 1000, target user 3000 saved 1000", 1000, 1000, 3000, 1000);
    by_users("named by real user 3000 as 1000, target user 2000 saved 1000", 3000, 1000, 2000,
             1000);

    // A group owner: only the group's processes, not another group's nor the parent.
    sigset_t io;
    sigemptyset(&io);
    sigaddset(&io, SIGIO);
    sigprocmask(SIG_BLOCK, &io, 0);
    int ready[2], go[2], report[2], other_ready[2], other_go[2], other_report[2];
    pipe(ready), pipe(go), pipe(report);
    pipe(other_ready), pipe(other_go), pipe(other_report);
    fflush(stdout);
    pid_t member = target((uid_t)-1, 0, 1, ready, go, report);
    pid_t other = target((uid_t)-1, 0, 1, other_ready, other_go, other_report);
    setpgid(member, member);
    name_and_write(0, 0, -member);
    printf("a group owner: its member %c, another group's process %c", tell(member, go, report),
           tell(other, other_go, other_report));
    sigset_t pending;
    sigpending(&pending);
    printf(", the parent %d\n", sigismember(&pending, SIGIO));
    return 0;
}
