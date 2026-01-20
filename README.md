# OpenCode-builder

A Rust CLI tool that manages OpenCode ([https://opencode.ai/](https://opencode.ai/)) configurations through filesystem-based templates.

## Warning

This is a quick ai coded proof of concept for making snapshots of different OpenCode configs for testing. Not at all designed for production use.

## Why?

OpenCode can help with many very different problem types. Rather than mixing all the use cases into a bloated OpenCode instance, this project allows you to build a collection of OpenCode capabilities/agents that best suit the purpose, sourced from a collection of primitives. You can use this with the merge/inheritance config approach so that you have a global config combined with the generated configs or you can spawn a docker container with the config to have an isolated set of capabilities in a sandbox.

## ✨ Features

`OpenCode-builder` is designed to streamline the process of managing your OpenCode configurations with a focus on simplicity, flexibility, and robust templating capabilities.

*   **Template-Driven Configuration**: Generate complex OpenCode setups from reusable, filesystem-based templates.
*   **Handlebars Templating**: Leverage the power of the `handlebars` engine for dynamic and expressive configuration generation.
*   **Rich Configuration Support**: Seamlessly handle configuration files in both JSONC (JSON with comments) and YAML formats using `serde_jsonc` and `serde_yaml`.
*   **Intuitive CLI**: Built with `clap` for clear, easy-to-use command-line arguments.
*   **Interactive Prompts**: Utilize `dialoguer` for guided, interactive setup flows, making configuration painless.
*   **Robust Error Handling**: Utilizes `anyhow` and `thiserror` for clean, contextual error reporting.

## 📦 Installation

To install `OpenCode-builder`, you must have the [Rust toolchain](https://www.rust-lang.org/tools/install) installed on your system.

Use `cargo` to install directly from the crates.io registry (or locally from the project root):

```bash
# Install from crates.io (if published)
cargo install OpenCode-builder
# OR build and install from the local repository
cargo install --path .
```

## 🚀 Usage

The primary use case for `OpenCode-builder` is applying a template to generate a new configuration.

### Basic Template Application

Assuming you have a template named `my_template` in your `templates/` directory:

```bash
opencode-builder apply my_template --output /path/to/new/config
```

Run the following command for a full list of commands and options:

```bash
opencode-builder --help
```

## 📐 Project Structure

The repository follows a standard Rust project structure with key directories dedicated to configurations:

| Directory | Purpose |
| :--- | :--- |
| `src/` | Contains all the core Rust source code for the CLI application. |
| `examples/` | Contains examples of how to use the CLI tool or various template configurations. |
| `templates/` | **The core template repository.** This is where all filesystem-based OpenCode templates are stored. |
| `Cargo.toml` | The project manifest defining dependencies (`clap`, `handlebars`, `serde`, etc.) and metadata. |

## 🤝 Contributing

Contributions, issues, and feature requests are welcome! Feel free to check [the issues page](https://github.com/yourusername/opencode-builder/issues).

## 📜 License

This project is licensed under the **MIT OR Apache-2.0** license. See the project root for details.
