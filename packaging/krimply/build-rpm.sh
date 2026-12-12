#!/usr/bin/env bash
set -euo pipefail

: "${KRIMPLY_GPG_PRIVATE_KEY:?Missing Krimply signing key}"

source /etc/os-release
dnf install -y curl git make patchelf rustup rpm-build rpm-sign createrepo_c
if ! command -v uv >/dev/null 2>&1; then
  dnf install -y uv || {
    curl -fsSL https://github.com/astral-sh/uv/releases/download/0.12.5/uv-x86_64-unknown-linux-musl.tar.gz \
      | tar -xz --strip-components=1 -C /usr/local/bin --wildcards '*/uv'
  }
fi
uv python install 3.13

if [[ ! -x /root/.cargo/bin/rustup ]]; then
  rustup-init -y --default-toolchain none --profile minimal
fi
export PATH="/root/.cargo/bin:${PATH}"

# FFmpeg from RPM Fusion
dnf install -y \
  "https://mirrors.rpmfusion.org/free/fedora/rpmfusion-free-release-${VERSION_ID}.noarch.rpm" \
  "https://mirrors.rpmfusion.org/nonfree/fedora/rpmfusion-nonfree-release-${VERSION_ID}.noarch.rpm"

git config --global --add safe.directory '*'
export SHRIMPLY_BUILD_GIT_HASH="${GITHUB_SHA:-$(git rev-parse HEAD)}"
rustup show

make deps-fedora DNF="dnf -y"
make native-deps

STAGE="/tmp/krimply-stage"
rm -rf "${STAGE}"
mkdir -p "${STAGE}"

make install-nori DESTDIR="${STAGE}" PREFIX=/usr CARGO='cargo --locked'

# Bundle runtime libraries as in Dockerfile
mkdir -p "${STAGE}/usr/lib/shrimply"
ldd "${STAGE}/usr/bin/shrimply-nori" | awk '{print $3}' | grep '^/' | sort -u \
  | grep -Ev '/(ld-linux[^/]*|libc|libm|libdl|libpthread|librt|libresolv)\.so' \
  | grep -Ev '/lib(GL|EGL|GLX|GLdispatch|drm|gbm|vulkan)\.so' \
  | grep -Ev '/libcuda\.so|/libnvidia-' \
  | xargs -r -I{} cp -Ln --remove-destination {} "${STAGE}/usr/lib/shrimply/" || true

for lib in "${STAGE}"/usr/lib/shrimply/*.so*; do
  [[ -e "${lib}" ]] && patchelf --set-rpath '$ORIGIN' "${lib}" || true
done

if [[ -d /usr/lib64/flexiblas ]]; then
  mkdir -p "${STAGE}/usr/lib/shrimply/flexiblas"
  cp -aL /usr/lib64/flexiblas/. "${STAGE}/usr/lib/shrimply/flexiblas/"
  cp -a /etc/flexiblasrc "${STAGE}/usr/lib/shrimply/flexiblasrc"
  ldd "${STAGE}"/usr/lib/shrimply/flexiblas/*.so* | awk '{print $3}' | grep '^/' | sort -u \
    | grep -Ev '/(ld-linux[^/]*|libc|libm|libdl|libpthread|librt|libresolv)\.so' \
    | grep -Ev '/lib(GL|EGL|GLX|GLdispatch|drm|gbm|vulkan)\.so' \
    | grep -Ev '/libcuda\.so|/libnvidia-' \
    | xargs -r -I{} cp -Ln --remove-destination {} "${STAGE}/usr/lib/shrimply/" || true
  for lib in "${STAGE}"/usr/lib/shrimply/*.so*; do
    [[ -e "${lib}" ]] && patchelf --set-rpath '$ORIGIN' "${lib}" || true
  done
  for lib in "${STAGE}"/usr/lib/shrimply/flexiblas/*.so*; do
    [[ -e "${lib}" ]] && patchelf --set-rpath '$ORIGIN:$ORIGIN/..' "${lib}" || true
  done
fi

patchelf --set-rpath '$ORIGIN/../lib/shrimply' "${STAGE}/usr/bin/shrimply-nori"
mv "${STAGE}/usr/bin/shrimply-nori" "${STAGE}/usr/bin/shrimply-nori.bin"
cat > "${STAGE}/usr/bin/shrimply-nori" <<'EOF'
#!/bin/sh
here="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
prefix="$(CDPATH= cd -- "$here/.." && pwd)"
export XDG_DATA_DIRS="$prefix/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
export FLEXIBLASRC="$prefix/lib/shrimply/flexiblasrc"
export FLEXIBLAS_LIBRARY_PATH="$prefix/lib/shrimply/flexiblas"
exec "$here/shrimply-nori.bin" "$@"
EOF
chmod 0755 "${STAGE}/usr/bin/shrimply-nori"

version="$(python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml","rb"))["workspace"]["package"]["version"])')"
commit_ts="$(TZ=UTC git show -s --format=%cd --date=format-local:%Y%m%d%H%M%S HEAD)"
short_sha="${SHRIMPLY_BUILD_GIT_HASH:0:12}"
release="0.${commit_ts}.git${short_sha}%{?dist}"

rpm_topdir="/tmp/rpmbuild"
rm -rf "${rpm_topdir}"
mkdir -p "${rpm_topdir}"/{BUILD,RPMS,SOURCES,SPECS,SRPMS}

rpmbuild -bb packaging/krimply/krimply.spec \
  --define "_topdir ${rpm_topdir}" \
  --define "_stagedir ${STAGE}" \
  --define "krimply_version ${version}" \
  --define "krimply_release ${release}"

export GNUPGHOME
GNUPGHOME="$(mktemp -d)"
trap 'gpgconf --kill gpg-agent || true; rm -rf -- "${GNUPGHOME}"' EXIT
gpg --batch --import packaging/krimply/krimply.asc
fingerprint="$(gpg --with-colons --show-keys packaging/krimply/krimply.asc | awk -F: '$1 == "fpr" {print $10; exit}')"
printf '%s\n' "${KRIMPLY_GPG_PRIVATE_KEY}" | gpg --batch --import
unset KRIMPLY_GPG_PRIVATE_KEY

mkdir -p dist
find "${rpm_topdir}/RPMS" -name '*.rpm' -exec cp -v {} dist/ \;
rpmsign --define "_gpg_name ${fingerprint}" --addsign dist/*.rpm
rpm --import packaging/krimply/krimply.asc
rpm --checksig dist/*.rpm
