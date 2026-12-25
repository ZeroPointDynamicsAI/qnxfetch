# qnxfetch 0.1.0 for QNX OS 8.0 x86_64

Use the target tar on a guest with ldqnx-64.so.2, libc.so.6, libgcc_s.so.1
and libsocket.so.4. Installation uses ksh and common QNX utilities. The
program itself requires no shell, service, Python, or network access.
Use a writable executable filesystem with roughly 3 MiB free for staging
and installation. Use private directories controlled by the installing user.

## Transfer

In QNX ksh create a fresh staging directory and note its printed path.

```sh
stage=$(mktemp -d /tmp/qnxfetch.XXXXXX)
echo "$stage"
```

On Ubuntu, from the project directory, substitute your guest and staging path.
Verify the archive against a trusted copy of SHA256SUMS before transfer.
The helper copies the tar only. Alternatively use SCP directly.

```sh
cd dist
sha256sum -c SHA256SUMS
scp qnxfetch-0.1.0-qnx8-x86_64.tar user@guest:/tmp/qnxfetch.XXXXXX/
```

If the guest lacks SFTP, use scp -O with a trusted guest supporting legacy SCP.
For forwarded SSH use scp -P followed by the host port. No SSH settings
are changed. The same target architecture can be staged on Proxmox after
checking the guest runtime and writable paths.

## Install in QNX ksh

From the same guest shell, run each step only if the previous one succeeds.

```sh
cd "$stage"
tar -xf qnxfetch-0.1.0-qnx8-x86_64.tar
cd qnxfetch-0.1.0-qnx8-x86_64
ksh install.sh /data/qnxfetch-0.1.0
/data/qnxfetch-0.1.0/qnxfetch
/data/qnxfetch-0.1.0/qnxfetch --full --privacy --json
```

The installer creates a new directory, checks the binary with POSIX cksum
and cmp, and runs --version. It refuses an existing directory. For a
non-root install use a fresh absolute directory under a writable home
instead. Keep the tar for removal. No profile or image edits are needed.
On a writable executable staging volume you can also run ./qnxfetch directly.

To use the short command in the current session only:

```sh
export PATH="/data/qnxfetch-0.1.0:$PATH"
qnxfetch --help
```

## Removal

From the same extracted package, or a fresh extraction of the same tar:

```sh
ksh uninstall.sh /data/qnxfetch-0.1.0
```

Use your actual destination. The script compares both installed files before
removal and leaves unrelated files alone. Remove staging files separately.

## Optional integration

For a new image, stage the binary and copyright notice alongside a copy
of the buildfile. Add entries such as these before running mkifs on the copy.
Ensure the runtime libraries above and loader are included in that image.

```text
[perms=0555] usr/bin/qnxfetch=qnxfetch
[perms=0444] usr/share/qnxfetch/COPYRIGHT-library.html=COPYRIGHT-library.html
```

From the staging directory on Ubuntu, source ~/qnx800/qnxsdp-env.sh and
run mkifs -v copied.build qnxfetch-test.ifs with a fresh output name.
Boot and validate in a separate test VM before deployment.

For optional interactive login display, the following is a manual ksh profile
example. No installer adds it. Substitute the installed path if needed.

```sh
case $- in
  *i*) if [ -t 1 ] && [ -x /data/qnxfetch-0.1.0/qnxfetch ]; then
         /data/qnxfetch-0.1.0/qnxfetch --privacy
       fi ;;
esac
```
