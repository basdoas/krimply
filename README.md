<p align="center">
  <img src="assets/icons/dev.shrimply.Shrimply.svg" alt="Shrimply logo" width="128">
</p>


# Krimply

**you're telling me a krimp made this video?!**
brah wtf is a krimp


Krimply is an cross platform video editor with absurd but usefully features like openUtau*, LMMS*, blender integrations with KDE like UI.
(features with '*' are dosent exists or not done yet)

**Krimply is a fork off [shrimply](https://github.com/soirihiroka/shrimply/)**

System requirements:
- GPU: Nvidia (Turing - Blackwell) | Intel (Linux GTK) | Apple Silicon GPU
- OS: Fedora 44 or equivalent | macOS 15+ | Windows 10+ (Community support)
- CPU: X86-64 (Linux/Windows) | Apple Silicon (macOS)
- Display environment: Wayland is required for Linux

However, if you noticed any performance/correctness issue, please open issues in [main project (recomended)](https://github.com/soirihiroka/shrimply/issues) or [this project](https://github.com/basdoas/krimply/issues).

See the original program shrimply's [documentation](https://shrimply.pages.dev) for more.

## Install

Updates are delivered automatically through Discover, `flatpak update`, or `dnf upgrade`.

### Flatpak (any Linux distro)

```sh
flatpak install --user https://basdoas.github.io/krimply/krimply.flatpakref
```

Update later with `flatpak update --user io.github.basdoas.Krimply` (or via Discover).
Direct downloads are available from the [GitHub releases](https://github.com/basdoas/krimply/releases/latest).

### Fedora DNF (Fedora 44 / 45)

Enable [RPM Fusion](https://rpmfusion.org/Configuration) (free & nonfree) first, then add the Krimply repository and install:

```sh
sudo dnf config-manager addrepo --from-repofile=https://basdoas.github.io/krimply/krimply.repo
sudo dnf install krimply
```

## Building

The KDE Breeze-styled Nori frontend is Krimply's main Linux application:

- Build and run: `make dev-nori` (or `make run`)
- Install: `make install-nori`
- GTK frontend (still available): `make dev` / `make install`

On Fedora, install the system dependencies first with `make deps-fedora`.

## Contributing

Contributions are welcome.

- Report and investigate in [main (recomended)](https://github.com/soirihiroka/shrimply/issues) [fork](https://github.com/basdoas/krimply/issues)
- Improve the documentation
- Translate the interface
- Test editing workflows and project importers

Read the [contribution terms](CONTRIBUTING.md) before submitting.

## License

Shrimply is licensed under the GNU General Public License, version 3 or later.
See [LICENSE](LICENSE).

Shrimply itself is free software, but some features depend on components that
are not free software. These include NVIDIA's [CUDA Toolkit and display
driver](https://docs.nvidia.com/cuda/eula/), [OptiX
SDK](https://developer.nvidia.com/designworks/optix/download), [Optical Flow
SDK](https://developer.nvidia.com/optical-flow-sdk), and [Video Codec
SDK](https://developer.nvidia.com/video-codec-sdk), as well as separately
licensed model weights. Those components retain their own license terms; see
the [license documentation](docs/source/licenses.rst) and
[third-party notices](THIRDPARTY.md) for details.
