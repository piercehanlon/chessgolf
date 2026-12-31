#!/usr/bin/env bash
# Runs one command with no network, no home folder and limits, in one folder.
# Needs bubblewrap, and util-linux and coreutils for the limits.
set -euo pipefail

usage() {
    cat >&2 <<'USAGE'
usage: isolate.sh --dir <folder> [options] -- <command> [argument...]
  --memory <MB>     address space for each process, 0 for no limit (1024)
  --processes <n>   processes and threads (64)
  --file-size <MB>  largest file that can be written (256)
  --tmp-size <MB>   size of the private /tmp (256)
  --timeout <s>     time until everything is stopped (600)
  --ro <folder>     also show this folder, read only, at the same path
  --tool <name> <folder>  show this folder, read only, as /tools/<name>
  --path <folder>   put this folder first in PATH
  --setenv <n> <v>  set a variable inside
The folder given by --dir is writable and appears as /engine.
USAGE
    exit 2
}

dir='' memory=1024 processes=64 file_size=256 tmp_size=256 timeout=600
path=/usr/bin:/bin
extra=()
variables=()

while (( $# )); do
    option=$1
    shift
    [[ $option == -- ]] && break
    (( $# )) || usage
    case $option in
        --dir) dir=$1 ;;
        --memory) memory=$1 ;;
        --processes) processes=$1 ;;
        --file-size) file_size=$1 ;;
        --tmp-size) tmp_size=$1 ;;
        --timeout) timeout=$1 ;;
        --ro)
            folder=$(realpath -e -- "$1")
            extra+=(--ro-bind "$folder" "$folder")
            ;;
        --tool)
            (( $# >= 2 )) && [[ $1 =~ ^[A-Za-z0-9][A-Za-z0-9._+-]*$ ]] || usage
            folder=$(realpath -e -- "$2")
            extra+=(--ro-bind "$folder" "/tools/$1")
            shift
            ;;
        --path) path=$(realpath -e -- "$1"):$path ;;
        --setenv)
            (( $# >= 2 )) || usage
            variables+=(--setenv "$1" "$2")
            shift
            ;;
        *) usage ;;
    esac
    shift
done

(( $# )) && [[ -d $dir ]] || usage
for number in "$memory" "$processes" "$file_size" "$tmp_size" "$timeout"; do
    [[ $number =~ ^[0-9]+$ ]] || usage
done
dir=$(realpath -e -- "$dir")

limits=(--nproc="$processes" --fsize=$(( file_size << 20 )) --core=0)
(( memory == 0 )) || limits+=(--as=$(( memory << 20 )))

# Libraries and programs that nobody counted are hidden under an empty folder.
# A folder given by --ro comes after them, so it is still shown.
shopt -s nullglob
hidden=() closed=()
for folder in /usr/games /usr/local \
    /usr/{lib,lib32,lib64,libexec,share}/{,*/,*/*/,*/*/*/}{dist,site}-packages; do
    [[ -d $folder && ! -L $folder ]] || continue
    hidden+=(--tmpfs "$folder")
    closed+=(--remount-ro "$folder")
done

# The limits are set inside the sandbox, so that the process count covers only
# the sandbox. When the program that started this script dies, `timeout` is
# killed, then bubblewrap, and with it every process inside.
#
# The time limit is kept outside. Where the system confines a program
# (AppArmor, as for Ghostscript on some systems), that program does not accept
# a signal from inside the sandbox, not even KILL. Stopping the sandbox itself
# ends every process in it.
exec setpriv --pdeathsig KILL \
    /usr/bin/timeout --foreground --signal=KILL "$timeout" \
    bwrap \
    --unshare-all --unshare-user --disable-userns --cap-drop ALL \
    --die-with-parent --new-session --clearenv \
    --ro-bind /usr /usr \
    --symlink usr/bin /bin --symlink usr/sbin /sbin \
    --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
    --ro-bind-try /etc/alternatives /etc/alternatives \
    --ro-bind-try /etc/ld.so.cache /etc/ld.so.cache \
    --ro-bind-try /etc/fonts /etc/fonts \
    "${hidden[@]}" \
    --proc /proc --dev /dev \
    --size $(( tmp_size << 20 )) --tmpfs /tmp \
    --bind "$dir" /engine --chdir /engine \
    "${extra[@]}" \
    "${closed[@]}" \
    --remount-ro /dev --remount-ro / \
    --setenv PATH "$path" --setenv HOME /tmp --setenv LANG C.UTF-8 \
    --setenv PYTHONUNBUFFERED 1 --setenv PYTHONDONTWRITEBYTECODE 1 \
    "${variables[@]}" \
    -- /usr/bin/prlimit "${limits[@]}" -- "$@"
