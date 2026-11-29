// A POSIX timer aimed at a thread (SIGEV_THREAD_ID) that has ended: its expiry sends nothing, and
// the process goes on. Also a timer aimed at a live thread, whose signal that thread takes.
#define _GNU_SOURCE
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>

static volatile int handled;
static volatile pid_t handled_by;
static void record(int signal) {
    (void)signal;
    handled++;
    handled_by = syscall(SYS_gettid);
}

// The kernel's struct sigevent, whose thread id the C library names differently.
struct kernel_sigevent {
    long value;
    int signo;
    int notify;
    int tid;
    int pad[11];
};

static int aim_at_self(long nanoseconds) {
    struct kernel_sigevent event;
    memset(&event, 0, sizeof event);
    event.notify = SIGEV_THREAD_ID;
    event.signo = SIGUSR1;
    event.tid = syscall(SYS_gettid);
    int timer = 0;
    syscall(SYS_timer_create, CLOCK_MONOTONIC, &event, &timer);
    struct itimerspec when = {{0, 0}, {0, nanoseconds}};
    syscall(SYS_timer_settime, timer, 0, &when, 0);
    return timer;
}

static void *aim_and_end(void *unused) {
    aim_at_self(100000000);
    return unused;
}

static volatile pid_t live_tid;
static void *aim_and_wait(void *unused) {
    live_tid = syscall(SYS_gettid);
    aim_at_self(50000000);
    while (!handled)
        usleep(1000);
    return unused;
}

int main(void) {
    setvbuf(stdout, 0, _IOLBF, 0);
    signal(SIGUSR1, record);
    pthread_t thread;
    pthread_create(&thread, 0, aim_and_end, 0);
    pthread_join(thread, 0);
    usleep(300000);
    printf("after the timer of an ended thread expired: handled %d, still here\n", handled);
    pthread_create(&thread, 0, aim_and_wait, 0);
    pthread_join(thread, 0);
    printf("a live thread's timer: handled %d by that thread %d\n", handled, handled_by == live_tid);
    return 0;
}
