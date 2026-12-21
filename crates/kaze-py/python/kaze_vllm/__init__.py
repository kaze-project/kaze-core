"""A kaze manifest as a vLLM model.

vLLM keeps everything it owns: the scheduler, the block pool and the KV
cache memory, the input buffers, the CUDA graphs, sampling. kaze replaces
the model: its forward is one or more programs of a manifest whose states
are host states, bound to the pages vLLM allocated for each layer.

    pip install kaze-llm
    KAZE_MANIFEST=<manifest.json> KAZE_KERNELS=<cubin dir> \\
      vllm serve <checkpoint> --hf-overrides '{"architectures": ["KazeForCausalLM"]}' ...

The manifest (kern-qwen38's `qwen38_vllm.py` writes one) follows a small contract,
see `model.py`: host states `kv.l<i>` / `gdn.l<i>` per layer, programs
`prefill` (up to `batch.groups` sequences), `decode` (one row per sequence)
and `head`.
"""


def register() -> None:
    from vllm import ModelRegistry

    if "KazeForCausalLM" not in ModelRegistry.get_supported_archs():
        ModelRegistry.register_model("KazeForCausalLM", "kaze_vllm.model:KazeForCausalLM")
