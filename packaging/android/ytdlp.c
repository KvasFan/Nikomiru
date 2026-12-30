// SPDX-License-Identifier: GPL-3.0-only
//
// yt-dlp as a program of the Android package (PORT-006, PLY-023): Android
// runs only programs that came with the app, and yt-dlp is a Python script.
// This runs it in CPython's library, from the folder NIKOMIRU_PYTHON names
// (lib/python3.*, and yt-dlp itself).

#include <Python.h>
#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    const char *home = getenv("NIKOMIRU_PYTHON");
    if (home == NULL) {
        fputs("NIKOMIRU_PYTHON is not set\n", stderr);
        return 2;
    }
    char script[4096];
    if (snprintf(script, sizeof script, "%s/yt-dlp", home) >= (int)sizeof script) {
        return 2;
    }
    // nothing of the environment changes what runs but the folder above
    setenv("PYTHONHOME", home, 1);
    unsetenv("PYTHONPATH");
    unsetenv("PYTHONSTARTUP");
    char **args = calloc((size_t)argc + 3, sizeof *args);
    if (args == NULL) {
        return 2;
    }
    int n = 0;
    args[n++] = argv[0];
    args[n++] = "-s"; // no folder of the user's
    args[n++] = script;
    for (int i = 1; i < argc; i++) {
        args[n++] = argv[i];
    }
    return Py_BytesMain(n, args);
}
