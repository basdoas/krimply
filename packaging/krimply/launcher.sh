#!/bin/sh
set -eu

here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
prefix="$(CDPATH= cd -- "$here/.." && pwd)"
export SHRIMPLY_APPLICATION_ID=io.github.basdoas.Krimply
export XDG_DATA_DIRS="$prefix/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
export FLEXIBLASRC="$prefix/lib/shrimply/flexiblasrc"
export FLEXIBLAS_LIBRARY_PATH="$prefix/lib/shrimply/flexiblas"
exec "$here/krimply.bin" "$@"
