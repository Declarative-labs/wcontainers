/* Handlers of one argument, installed before main by this library, which the earlier-action test preloads in a child:
   for SIGTRAP one that ends the process with a status of its own; for SIGSEGV one that faults inside itself the first
   time (a status of its own if the store did not fault) and ends the process with another status the second. */
#include <signal.h>
#include <stdint.h>
#include <unistd.h>

enum { ONE_ARGUMENT_EXIT = 71, FAULTED_TWICE_EXIT = 72, NEVER_FAULTED_EXIT = 73 };

/* An address in the page at zero, which no process maps, written through a plain integer so that the compiler keeps
   the store. */
static const uintptr_t UNMAPPED = 0x10;

static volatile int faults;

static void taken(int signal) {
    (void)signal;
    _exit(ONE_ARGUMENT_EXIT);
}

static void faulted(int signal) {
    (void)signal;
    faults += 1;
    if (faults == 1) {
        *(volatile int *)UNMAPPED = 0;
        _exit(NEVER_FAULTED_EXIT);
    }
    _exit(FAULTED_TWICE_EXIT);
}

static void install_one(int signal, void (*handler)(int)) {
    struct sigaction action = {0};
    action.sa_handler = handler;
    sigemptyset(&action.sa_mask);
    sigaction(signal, &action, 0);
}

__attribute__((constructor)) static void install(void) {
    install_one(SIGTRAP, taken);
    install_one(SIGSEGV, faulted);
}
