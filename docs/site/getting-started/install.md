# Install

`kaze` is one static-looking binary: it links no CUDA library and loads the
NVIDIA driver and cuBLAS at first use. Install a release, or build it from
source; either way there is no toolkit and no Python to set up.

## Requirements

| | |
| --- | --- |
| OS / arch | Linux x86_64 or aarch64, glibc 2.28 or newer |
| Driver | supports CUDA 13 (r580 or newer) |
| Runtime libraries | `libcublas.so.13` and `libcublasLt.so.13` on the loader path: a CUDA 13 toolkit, an `nvidia/cuda:13.*-runtime` image, or `pip install nvidia-cublas-cu13` with `LD_LIBRARY_PATH` pointing into it |
| GPU | whatever the kernels you load were built for (the published Qwen3.8 registry is `sm_103a`) |

## From a release

```sh
curl -fsSL https://core.kaze-project.org/install.sh | sh
kaze --version
```

The script downloads `kaze-<arch>-unknown-linux-gnu.tar.gz` and
`SHA256SUMS` from the latest GitHub release, verifies the checksum and
installs one file to `~/.local/bin/kaze`. It does not use sudo or edit your
shell profile; if the directory is not on `PATH` it prints the `export` to
add. Afterwards it looks at the machine and warns, without failing, about a
missing driver or cuBLAS.

- `KAZE_VERSION=v0.5.0` pins a release
- `KAZE_INSTALL_DIR=/opt/bin` picks the directory
- `KAZE_BASE_URL=…` points at a mirror or an offline copy of the assets

Upgrading is the same line again; uninstalling is deleting the file.

## From source

```sh
git clone https://github.com/kaze-project/kaze-core.git
cd kaze
cargo build --release
./target/release/kaze --version
```

Needs Rust and a C++ compiler. The CUDA API the runtime binds is fixed by
the pinned `cudarc` feature, so no CUDA toolkit is involved in the build.
With a `kaze.toml` that names a target ([Run a model](/guides/run-a-model)),
`./target/release/kaze run <target>` works as the released binary does.

Dense Qwen3 models are maintained in
[kern-qwen3](https://github.com/pegainfer-project/kern-qwen3). Follow that
repository for kernel builds and manifest generation.

## kaze-serve

The HTTP server is a workspace member that a bare `cargo build` skips (it
carries the OpenAI front end and its dependencies) and is not in the release
archive yet. It builds from the same checkout and needs `pkg-config`,
`libssl-dev` and `protobuf-compiler` on Debian/Ubuntu:

```sh
cargo build --release -p kaze-serve
target/release/kaze-serve --help
```

## Verify a manifest without a GPU

The manifest verifier is a pure Rust crate. It is what CI and editors can
run on a machine with no CUDA at all:

```sh
cargo run -p kaze-manifest --example verify -- examples/minimal.json

./target/release/kaze verify path/to/manifest.json   # the CLI's version: also prints the serving protocol
```

The published [JSON Schema](https://core.kaze-project.org/schema/manifest-v7.schema.json)
gives editor completion and early validation; `kaze verify` remains
authoritative, since it runs the verifier the runtime itself uses.

## Next

- [Quick start](/getting-started/): run Qwen3.8-27B end to end
- [The model artifact](/concepts/artifact): what a manifest declares
