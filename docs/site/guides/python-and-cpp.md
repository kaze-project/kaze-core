# Run without Rust: Python & C++20

A kaze manifest is a typed, language-agnostic JSON contract of buffers, states,
ops, and programs. The Rust runtime is one consumer of that contract, not the
only one: anything that can parse the manifest, verify its kernel hashes, and
issue CUDA launches can run the same model artifact unchanged.

![Manifest consumers](/figures/manifest-consumers.svg)

Two standalone reference consumers live under `examples/`—one in pure Python
and one in zero-dependency C++20—showing how little code it takes to drive a
manifest without `crates/`.

## Pure Python (`examples/python`)

`examples/python/` pairs a zero-dependency v7 manifest parser and `Protocol`
projection (`manifest.py`) with a single-GPU executor over `cuda-python`,
PyTorch, and `safetensors` (`executor.py`).

Run the pure-CPU manifest unit tests:

```sh
python3 -m unittest discover -s examples/python -p test_manifest.py
```

Generate text from a `kaze.toml` target:

```sh
python3 examples/python/run.py \
  --config /path/to/kaze.toml \
  --prompt "The capital of France is"
```

Start the stdlib continuous-batching OpenAI HTTP/SSE server:

```sh
python3 examples/python/server.py \
  --config /path/to/kaze.toml \
  --port 8000
```

## Pure C++20 (`examples/cpp`)

`examples/cpp/` is a self-contained C++20 runner with no external build-time
dependencies—not even the CUDA toolkit. It parses JSON and projects `Protocol`
in headers (`json.hpp`, `manifest.hpp`), loads `libcuda.so.1` and
`libcublasLt.so` via `dlopen` (`cuda_api.hpp`), and verifies cubin SHA-256
hashes, mmaps safetensors, encodes TMA tensormaps, and captures CUDA graphs
(`executor.hpp`).

Build `kaze-run` and run its pure-CPU unit tests:

```sh
make -C examples/cpp test
```

Run greedy generation from token IDs:

```sh
./examples/cpp/kaze-run \
  --manifest /path/to/manifest.json \
  --kernels /path/to/cubins \
  --weights /path/to/checkpoint \
  --tokens 791,6864,315,9822,374 \
  --steps 32
```

## Consumer comparison

| | Rust (`kaze-serve` / `kaze`) | `examples/python` | `examples/cpp` |
| --- | --- | --- | --- |
| Role | Production runtime & server | Reference Python runner & server | Zero-dependency C++20 runner |
| GPU scope | Single GPU, TP/EP, PP, P/D | Single GPU | Single GPU |
| Runtime dependencies | NVIDIA driver + `libcublas` (`dlopen`) | `cuda-python`, PyTorch, `safetensors` | NVIDIA driver + `libcublasLt` (`dlopen`) |
| Entry points | `kaze-serve`, `kaze run`, `kaze test`, `kaze bench` | `run.py`, `server.py` | `kaze-run` (token IDs) |
| Serving features | OpenAI API, prefix cache, spec decode, GPU tracing | Minimal continuous-batching OpenAI HTTP/SSE | CLI prefill + decode / spec rounds |
| CUDA graphs | Yes | Yes | Yes |
