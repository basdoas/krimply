%global debug_package %{nil}
%define _build_id_links none

%global __requires_exclude_from ^/usr/lib/shrimply/.*$
%global __provides_exclude_from ^/usr/lib/shrimply/.*$
%global __requires_exclude ^(libcuda|libnvidia-.*|libav.*|libsw.*|libpostproc)\\.so.*$

Name:           krimply
Version:        %{krimply_version}
Release:        %{krimply_release}
Summary:        A simple yet powerful cross-platform video editor (KDE/Qt)
License:        GPL-3.0-or-later
URL:            https://github.com/basdoas/krimply
ExclusiveArch:  x86_64

Requires:       qt6-qtdeclarative
Requires:       qt6-qtbase-gui
Recommends:     kf6-qqc2-desktop-style
Recommends:     kf6-kirigami
Recommends:     breeze-icon-theme

%description
Krimply is a fork of Shrimply with a native KDE Plasma look and feel,
built on Qt Quick and hardware-accelerated video rendering.

%install
rm -rf %{buildroot}
mkdir -p %{buildroot}
cp -a %{_stagedir}/. %{buildroot}/
find %{buildroot} \( -type f -o -type l \) | sed "s|^%{buildroot}||" | sed 's/^/"/; s/$/"/' > files.list

%files -f files.list
%dir /usr/libexec/shrimply
%dir /usr/libexec/shrimply/qt
%dir /usr/lib/shrimply
%dir /usr/share/shrimply
