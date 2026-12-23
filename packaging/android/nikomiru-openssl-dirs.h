/* SPDX-License-Identifier: GPL-3.0-only */

/*
 * Included first in every C file built for Android (`cargo xtask android`
 * passes `-include` in CFLAGS and this folder in CPATH), after the command
 * line's definitions.
 *
 * OpenSSL, built with the app (`vendored`), compiles in the folders of its
 * engines and modules from its install prefix, which is the build machine's
 * `target/` folder: the APK would carry the builder's home path. These are
 * OpenSSL's own defaults for its default prefix /usr/local instead. Neither
 * folder exists on a phone, and the static build loads no module or engine
 * from them (`no-module`), so nothing changes at run time.
 *
 * Only directives, so assembler sources can include it too.
 */
#ifdef ENGINESDIR
#undef ENGINESDIR
#define ENGINESDIR "/usr/local/lib/engines-3"
#endif
#ifdef MODULESDIR
#undef MODULESDIR
#define MODULESDIR "/usr/local/lib/ossl-modules"
#endif
