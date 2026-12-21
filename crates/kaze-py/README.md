# kaze-llm

[kaze](https://github.com/kaze-project/kaze-core) runs a model as a manifest: a typed declaration of
buffers, states, ops and programs, compiled kernels, and weights. This package is kaze for Python:

- `kaze`: the runtime binding (`kaze.Runtime`), the readers of a manifest's host contract
  (`kaze.host`), the rank group over `torch.distributed` (`kaze.group`) and the kernel tracer
  (`kaze.trace`);
- `kaze_vllm`: a vLLM plugin that runs a manifest as the model;
- `kaze_sglang`: the same for SGLang.

```bash
pip install kaze-llm
hf download Pegainfer/kern-qwen38-sm103 --local-dir kern-qwen38
KAZE_MANIFEST=kern-qwen38/manifests/qwen3.8-27b-vllm.json KAZE_KERNELS=kern-qwen38/cubins \
vllm serve Qwen/Qwen3.8-27B --hf-overrides '{"architectures": ["KazeForCausalLM"]}' \
  --max-num-seqs 128 --max-num-batched-tokens 8192 --enable-prefix-caching \
  -cc '{"mode": 0, "cudagraph_mode": "FULL_DECODE_ONLY"}'
```

Linux x86_64 and aarch64, Python 3.10 or newer. The runtime loads the NVIDIA driver (CUDA 13, r580 or
newer) and cuBLAS 13 when it first runs; torch comes from the engine. The plugins do nothing unless
`KAZE_MANIFEST` is set. Guides: [vLLM](https://github.com/kaze-project/kaze-core/blob/main/docs/vllm.md),
[SGLang](https://github.com/kaze-project/kaze-core/blob/main/docs/sglang.md).
