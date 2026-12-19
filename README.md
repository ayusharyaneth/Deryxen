<div align="center">

# ✦ Deryxen

### Shape your desktop. Your way.

A customizable Windows desktop experience designed to bring your applications, useful information, and everyday controls into one cohesive workspace.

<p>
  <img src="https://img.shields.io/badge/Language-Rust-CE422B?style=flat-square&logo=rust&logoColor=white" alt="Rust"/>
  <img src="https://img.shields.io/badge/Platform-Windows-0078D4?style=flat-square&logo=windows&logoColor=white" alt="Windows"/>
  <img src="https://img.shields.io/badge/Stage-Early%20Development-orange?style=flat-square" alt="Early development"/>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat-square" alt="MIT License"/></a>
</p>

[✨ Overview](#-overview) · [🧩 Experience](#-planned-experience) · [🚧 Status](#-development-status) · [📚 Documentation](#-documentation)

</div>

---

> [!IMPORTANT]
> **Deryxen is in early development.** There is no public installer or signed release yet. The dock is implemented and builds from source on Windows, but capabilities described in product sections may still be planned rather than shipped. See the [parity matrix](docs/parity-matrix.md) for an honest feature status.

## ✨ Overview

Deryxen is a Windows desktop customization project built around a simple idea: your desktop should adapt to you.

The vision is to bring application access, glanceable information, system insights, and visual personalization together in a single, consistent experience. The aim is a workspace that feels personal, stays useful, and avoids unnecessary clutter.

Deryxen is intended to be developed with **Rust** for **Windows**.

## 🧩 Planned Experience

The product direction currently focuses on five connected areas:

| Area | What it aims to provide |
|---|---|
| 🚀 **Application Dock** | A customizable place for quick access to frequently used applications. |
| 🧱 **Desktop Widgets** | Compact, interactive surfaces for useful information and everyday controls. |
| 📊 **System Insights** | An at-a-glance view of system activity and resource usage. |
| 🎨 **Personalization** | Appearance and theme options to shape the desktop around your preferences. |
| ⌨️ **Shortcuts & Controls** | Convenient access to common actions and workflows. |

*These are planned capabilities. Their scope and implementation may evolve during development.*

## 🎯 Design Principles

- **Personal by design** — make the workspace adaptable to individual preferences.
- **Useful at a glance** — keep relevant information and common actions easy to reach.
- **Consistent experience** — bring the different parts of the desktop together with a coherent design.
- **Focused by default** — prioritize clarity and avoid unnecessary visual clutter.

## 🚧 Development Status

| Project area | Current status |
|---|---|
| 🧭 Product direction | Initial concept defined |
| 🦀 Primary language | Rust |
| 🪟 Target platform | Windows 10/11, x64 |
| ⚙️ Application implementation | Working dock: launcher, tasks, 7 modules, 24 commands, native settings, persistent config |
| 📦 Public builds and releases | Source build only; no installer or signed release yet |

The application builds from source with the MSVC Rust toolchain and runs on Windows 10/11 x64. See [Building and running](docs/build.md). ARM64 is not built or tested. An installer and public release are still to come.

## 🛠️ Technology Direction

| Layer | Direction |
|---|---|
| 🦀 Language | Rust |
| 🪟 Platform | Win32 through hand-written, documented FFI declarations |
| 🎨 Rendering | CPU rasterizer (`tiny-skia` + `fontdue`) into a per-pixel-alpha layered window |
| 🖼️ Settings UI | Native Win32 controls |
| 📦 Build & release | Cargo workspace; MSVC toolchain; no installer yet |

## 📚 Documentation

| Resource | Description |
|---|---|
| 🏗️ [Architecture](docs/architecture.md) | Crate layout, rendering pipeline, interaction model, technical decisions. |
| 📊 [Parity matrix](docs/parity-matrix.md) | Implemented, partial and unsupported features against the reference dock. |
| 🧪 [Testing](docs/testing.md) | Automated tests and manual verification. |
| 🔨 [Building and running](docs/build.md) | Toolchain requirements, build commands, configuration paths. |
| 🔬 [Reverse-engineering analysis](docs/reverse-engineering/01-reference-analysis.md) | The behavioural reference study that informed the design. |
| 📝 [Changelog](CHANGELOG.md) | Track notable project updates. |
| 🤝 [Contributing](CONTRIBUTING.md) | Read the contribution guidelines. |
| 🔐 [Security](SECURITY.md) | Learn how to report a potential vulnerability. |
| ⚖️ [MIT License](LICENSE) | Review the project's license. |

## 🤝 Contributing

Deryxen is at an early stage, and its development conventions are still being established.

Before proposing a change:

1. Read the [contribution guidelines](CONTRIBUTING.md).
2. Review the current project direction and status.
3. For substantial proposals, explain the problem and intended benefit before implementation.

Keep contributions focused and ensure documentation describes actual project behaviour—not planned functionality as if it already exists.

## 🔐 Security

Please do not disclose suspected vulnerabilities in public issues or discussions. Follow the private reporting instructions in [SECURITY.md](SECURITY.md).

## ⚖️ License

Deryxen is distributed under the [MIT License](LICENSE).

