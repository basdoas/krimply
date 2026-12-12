#!/usr/bin/env bash
set -euo pipefail

: "${KRIMPLY_GPG_PRIVATE_KEY:?Missing Krimply signing key}"

source /etc/os-release
dnf install -y curl git make patchelf rustup rpm-build rpm-sign createrepo_c

if [[ ! -x /root/.cargo/bin/rustup ]]; then
  rustup-init -y --default-toolchain none --profile minimal
fi
export PATH="/root/.cargo/bin:${PATH}"

# FFmpeg from RPM Fusion
dnf install -y \
  "https://mirrors.rpmfusion.org/free/fedora/rpmfusion-free-release-${VERSION_ID}.noarch.rpm" \
  "https://mirrors.rpmfusion.org/nonfree/fedora/rpmfusion-nonfree-release-${VERSION_ID}.noarch.rpm"

make deps-fedora DNF="dnf -y"
make qt-native-deps

# CUDA from NVIDIA repo, falling back to the newest lower Fedora repo if needed.
cuda_repo_ver=""
for v in $(seq "${VERSION_ID}" -1 40); do
  url="https://developer.download.nvidia.com/compute/cuda/repos/fedora${v}/x86_64/cuda-fedora${v}.repo"
  if curl -fsIL "${url}" >/dev/null 2>&1; then
    cuda_repo_ver="${v}"
    curl -fsSL -o /etc/yum.repos.d/cuda-fedora.repo "${url}"
    break
  fi
done
test -n "${cuda_repo_ver}" || { echo "No NVIDIA CUDA repo found for Fedora <= ${VERSION_ID}" >&2; exit 1; }

# Prefer cuda-toolkit-12-9 when available in that repo, else fall back to cuda-toolkit.
if dnf list --available cuda-toolkit-12-9 >/dev/null 2>&1; then
  dnf install -y cuda-toolkit-12-9
  export CUDA_HOME=/usr/local/cuda-12.9
else
  dnf install -y cuda-toolkit
  export CUDA_HOME=/usr/local/cuda
fi
export CUDA_TOOLKIT_PATH="${CUDA_HOME}"

ln -sf libcuda.so "${CUDA_HOME}/lib64/stubs/libcuda.so.1"
export LD_LIBRARY_PATH="${CUDA_HOME}/lib64/stubs:${LD_LIBRARY_PATH:-}"
export LIBRARY_PATH="${CUDA_HOME}/lib64/stubs:${LIBRARY_PATH:-}"

git config --global --add safe.directory '*'
export SHRIMPLY_BUILD_GIT_HASH="${GITHUB_SHA:-$(git rev-parse HEAD)}"
rustup show

STAGE="/tmp/krimply-stage"
rm -rf "${STAGE}"
mkdir -p "${STAGE}"

make qt-release
make install-qt DESTDIR="${STAGE}" PREFIX=/usr

# Convenience symlink on PATH and rename MIME xml to avoid colliding with Shrimply
install -d "${STAGE}/usr/bin"
ln -s ../libexec/shrimply/qt/shrimply "${STAGE}/usr/bin/krimply"
if [[ -f "${STAGE}/usr/share/mime/packages/dev.shrimply.Shrimply-mime.xml" ]]; then
  mv "${STAGE}/usr/share/mime/packages/dev.shrimply.Shrimply-mime.xml" \
     "${STAGE}/usr/share/mime/packages/io.github.basdoas.Krimply.xml"
fi

# Bundle runtime libraries as in Dockerfile
mkdir -p "${STAGE}/usr/lib/shrimply"
for bin in libexec/shrimply/qt/shrimply libexec/shrimply/qt/shrimply-editor; do
  ldd "${STAGE}/usr/${bin}" | awk '{print $3}' | grep '^/' || true
done | sort -u \
  | grep -Ev '/(ld-linux[^/]*|libc|libm|libdl|libpthread|librt|libresolv)\.so' \
  | grep -Ev '/lib(GL|EGL|GLX|GLdispatch|drm|gbm)\.so' \
  | grep -Ev '/libcuda\.so|/libnvidia-' \
  | xargs -r -I{} cp -Ln --remove-destination {} "${STAGE}/usr/lib/shrimply/"

for lib in "${STAGE}"/usr/lib/shrimply/*.so*; do
  [[ -e "${lib}" ]] && patchelf --set-rpath '$ORIGIN' "${lib}" || true
done

if [[ -d /usr/lib64/flexiblas ]]; then
  mkdir -p "${STAGE}/usr/lib/shrimply/flexiblas"
  cp -aL /usr/lib64/flexiblas/. "${STAGE}/usr/lib/shrimply/flexiblas/"
  cp -a /etc/flexiblasrc "${STAGE}/usr/lib/shrimply/flexiblasrc"
  ldd "${STAGE}"/usr/lib/shrimply/flexiblas/*.so* | awk '{print $3}' | grep '^/' | sort -u \
    | grep -Ev '/(ld-linux[^/]*|libc|libm|libdl|libpthread|librt|libresolv)\.so' \
    | grep -Ev '/lib(GL|EGL|GLX|GLdispatch|drm|gbm)\.so' \
    | grep -Ev '/libcuda\.so|/libnvidia-' \
    | xargs -r -I{} cp -Ln --remove-destination {} "${STAGE}/usr/lib/shrimply/" || true
  for lib in "${STAGE}"/usr/lib/shrimply/*.so*; do
    [[ -e "${lib}" ]] && patchelf --set-rpath '$ORIGIN' "${lib}" || true
  done
  for lib in "${STAGE}"/usr/lib/shrimply/flexiblas/*.so*; do
    [[ -e "${lib}" ]] && patchelf --set-rpath '$ORIGIN:$ORIGIN/..' "${lib}" || true
  done
fi

for bin in libexec/shrimply/qt/shrimply libexec/shrimply/qt/shrimply-editor; do
  patchelf --set-rpath '$ORIGIN/../../../lib/shrimply' "${STAGE}/usr/${bin}"
  mv "${STAGE}/usr/${bin}" "${STAGE}/usr/${bin}.bin"
  cat > "${STAGE}/usr/${bin}" <<EOF
#!/bin/sh
here="\$(CDPATH= cd -- "\$(dirname -- "\$0")" && pwd)"
prefix="\$(CDPATH= cd -- "\$here/../../.." && pwd)"
export XDG_DATA_DIRS="\$prefix/share:\${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
export FLEXIBLASRC="\$prefix/lib/shrimply/flexiblasrc"
export FLEXIBLAS_LIBRARY_PATH="\$prefix/lib/shrimply/flexiblas"
exec "\$here/${bin##*/}.bin" "\$@"
EOF
  chmod 0755 "${STAGE}/usr/${bin}"
done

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
