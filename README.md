<p align="center">
  <img src="assets/icons/dev.shrimply.Shrimply.svg" alt="Shrimply logo" width="128">
</p>


# Krimply

**you're telling me a krimp made this video?!**
brah wtf is a krimp


Krimply is a simple yet powerful cross-platform video editor.

**Krimply is a fork off [shrimply](https://github.com/soirihiroka/shrimply/)**

System requirements:
- GPU: Nvidia (Turing - Blackwell) | Intel (Linux GTK) | Apple Silicon GPU
- OS: Fedora 44 or equivalent | macOS 15+ | Windows 10+ (Community support)
- CPU: X86-64 (Linux/Windows) | Apple Silicon (macOS)
- Display environment: Wayland is required for Linux

However, if you noticed any performance/correctness issue, please open issues in [main project (recomended)](https://github.com/soirihiroka/shrimply/issues) or [this project](https://github.com/basdoas/krimply/issues).

See the original program shrimply's [documentation](https://shrimply.pages.dev) for more.

## Building

The Qt/KDE frontend is Krimply's main Linux application:

- Build and run: `make dev-qt` (or `make run`)
- Install: `make install-qt`
- GTK frontend (still available): `make dev` / `make install`

On Fedora, install the Qt/KDE dependencies first:

```sh
sudo dnf install qt6-qtbase-devel qt6-qtdeclarative-devel kf6-qqc2-desktop-style kf6-kirigami
```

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