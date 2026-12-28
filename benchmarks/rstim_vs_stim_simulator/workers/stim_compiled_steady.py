from __future__ import annotations

import argparse
from concurrent.futures import ProcessPoolExecutor
import hashlib
import json
import multiprocessing
import os
import struct
import sys
import time
from pathlib import Path

from benchmarks.rstim_vs_stim_simulator import run_compiled_steady as protocol

_POOL_SAMPLER: object | None = None
_POOL_WORKLOAD: str = "sample"


def _pool_init(input_path_str: str, workload: str, seed_base: int) -> None:
    global _POOL_SAMPLER, _POOL_WORKLOAD
    import stim

    _POOL_WORKLOAD = workload
    input_text = Path(input_path_str).read_text(encoding="utf-8")
    worker_seed = seed_base + (os.getpid() & 0xFFFF)
    if workload == "sample-dem":
        dem = stim.DetectorErrorModel(input_text)
        _POOL_SAMPLER = dem.compile_sampler(seed=worker_seed)
    elif workload == "detect":
        circuit = stim.Circuit(input_text)
        _POOL_SAMPLER = circuit.compile_detector_sampler(seed=worker_seed)
    else:
        circuit = stim.Circuit(input_text)
        _POOL_SAMPLER = circuit.compile_sampler(seed=worker_seed)


def _pool_sample(shots: int) -> bytes:
    assert _POOL_SAMPLER is not None
    if _POOL_WORKLOAD == "sample-dem":
        dets, obs, _ = _POOL_SAMPLER.sample(shots=shots, bit_packed=True)
        return dets.tobytes(order="C") + obs.tobytes(order="C")
    if _POOL_WORKLOAD == "detect":
        dets, obs = _POOL_SAMPLER.sample(shots=shots, separate_observables=True, bit_packed=True)
        return dets.tobytes(order="C") + obs.tobytes(order="C")
    return _POOL_SAMPLER.sample(shots=shots, bit_packed=True).tobytes(order="C")


def _pool_noop(_: int) -> int:
    return 1


def _fixture_sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def _write_error(message: object) -> None:
    protocol.write_frame(sys.stdout.buffer, protocol.ERROR, str(message).encode())


def _shard_counts(total_shots: int, threads: int) -> list[int]:
    n = max(1, min(threads, max(1, total_shots)))
    base = total_shots // n
    rem = total_shots % n
    return [base + (1 if idx < rem else 0) for idx in range(n) if base + (1 if idx < rem else 0) > 0]


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Run the compiled steady-state Stim worker.")
    parser.add_argument("--variant", choices=("stim-precompiled", "stim-direct"), required=True)
    parser.add_argument("--input", type=Path, required=True)
    parser.add_argument("--seed", type=int, required=True)
    parser.add_argument("--workload", choices=("sample", "detect", "sample-dem"), default="sample")
    parser.add_argument("--threads", type=int, default=1)
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    try:
        args = parser.parse_args(argv)
    except SystemExit as error:
        if error.code == 0:
            return 0
        _write_error(parser.format_usage().strip())
        return int(error.code) if isinstance(error.code, int) else 2

    if args.threads < 1:
        _write_error("threads must be at least 1")
        return 1

    executor: ProcessPoolExecutor | None = None
    try:
        import stim

        if stim.__version__ != "1.15.0":
            raise RuntimeError(f"requires stim==1.15.0, got {stim.__version__}")

        input_text = args.input.read_text(encoding="utf-8")
        circuit = None
        dem = None
        sampler = None

        if args.workload == "sample-dem":
            precompile_started_ns = time.perf_counter_ns()
            dem = stim.DetectorErrorModel(input_text)
            if args.variant == "stim-precompiled":
                sampler = dem.compile_sampler(seed=args.seed)
            precompile_elapsed_ns = (
                max(1, time.perf_counter_ns() - precompile_started_ns)
                if args.variant == "stim-precompiled"
                else 0
            )
            num_det = dem.num_detectors
            num_obs = dem.num_observables
            measurement_count = num_det + num_obs
            bytes_per_shot = ((num_det + 7) // 8) + ((num_obs + 7) // 8)
        else:
            circuit = stim.Circuit(input_text)
            if args.variant == "stim-precompiled":
                precompile_started_ns = time.perf_counter_ns()
                if args.workload == "detect":
                    sampler = circuit.compile_detector_sampler(seed=args.seed)
                else:
                    sampler = circuit.compile_sampler(seed=args.seed)
                precompile_elapsed_ns = max(1, time.perf_counter_ns() - precompile_started_ns)
            else:
                precompile_elapsed_ns = 0
            if args.workload == "detect":
                num_det = circuit.num_detectors
                num_obs = circuit.num_observables
                measurement_count = num_det + num_obs
                bytes_per_shot = ((num_det + 7) // 8) + ((num_obs + 7) // 8)
            else:
                measurement_count = circuit.num_measurements
                bytes_per_shot = (measurement_count + 7) // 8

        if args.threads > 1 and args.variant == "stim-precompiled":
            ctx = multiprocessing.get_context("spawn")
            executor = ProcessPoolExecutor(
                max_workers=args.threads,
                mp_context=ctx,
                initializer=_pool_init,
                initargs=(str(args.input), args.workload, args.seed),
            )
            # Ensure all worker processes are initialized and precompiled before READY.
            list(executor.map(_pool_noop, range(args.threads)))

        telemetry = {
            "variant": args.variant,
            "precompile_elapsed_ns": precompile_elapsed_ns,
            "compile_count": 1 if sampler is not None else 0,
            "reference_build_count": 1 if sampler is not None else 0,
            "sample_call_count": 0,
            "fixture_sha256": _fixture_sha256(args.input),
            "measurement_count": measurement_count,
            "bytes_per_shot": bytes_per_shot,
        }
        protocol.write_frame(sys.stdout.buffer, protocol.READY, json.dumps(telemetry).encode())
    except Exception as error:
        if executor is not None:
            executor.shutdown(wait=False)
        _write_error(error)
        print(error, file=sys.stderr)
        return 1

    try:
        while True:
            try:
                frame_type, payload = protocol.read_frame(sys.stdin.buffer)
            except Exception as error:
                _write_error(error)
                return 1
            if frame_type == protocol.STOP:
                protocol.write_frame(sys.stdout.buffer, protocol.FINAL, json.dumps(telemetry).encode())
                return 0
            if frame_type != protocol.SAMPLE:
                _write_error(f"unexpected frame: {frame_type!r}")
                continue

            try:
                request = json.loads(payload)
                if not isinstance(request, dict):
                    raise ValueError("expected object")
                request_id = request["request_id"]
                shots = request["shots"]
            except (UnicodeDecodeError, json.JSONDecodeError, ValueError) as error:
                _write_error(f"invalid SAMPLE JSON: {error}")
                continue
            except KeyError as error:
                _write_error(f"invalid SAMPLE JSON: missing {error}")
                continue
            try:
                sample_started_ns = time.perf_counter_ns()
                if executor is not None and args.threads > 1:
                    shards = _shard_counts(shots, args.threads)
                    shard_bytes = list(executor.map(_pool_sample, shards))
                    sample_elapsed_ns = time.perf_counter_ns() - sample_started_ns
                    b8_started_ns = time.perf_counter_ns()
                    data = b"".join(shard_bytes)
                    b8_elapsed_ns = time.perf_counter_ns() - b8_started_ns
                elif args.workload == "sample-dem":
                    if sampler is None:
                        assert dem is not None
                        call_sampler = dem.compile_sampler(seed=args.seed + telemetry["sample_call_count"])
                        dets, obs, _ = call_sampler.sample(shots=shots, bit_packed=True)
                    else:
                        dets, obs, _ = sampler.sample(shots=shots, bit_packed=True)
                    sample_elapsed_ns = time.perf_counter_ns() - sample_started_ns
                    b8_started_ns = time.perf_counter_ns()
                    data = dets.tobytes(order="C") + obs.tobytes(order="C")
                    b8_elapsed_ns = time.perf_counter_ns() - b8_started_ns
                elif args.workload == "detect":
                    if sampler is None:
                        assert circuit is not None
                        call_sampler = circuit.compile_detector_sampler(
                            seed=args.seed + telemetry["sample_call_count"]
                        )
                        dets, obs = call_sampler.sample(
                            shots=shots, separate_observables=True, bit_packed=True
                        )
                    else:
                        dets, obs = sampler.sample(
                            shots=shots, separate_observables=True, bit_packed=True
                        )
                    sample_elapsed_ns = time.perf_counter_ns() - sample_started_ns
                    b8_started_ns = time.perf_counter_ns()
                    data = dets.tobytes(order="C") + obs.tobytes(order="C")
                    b8_elapsed_ns = time.perf_counter_ns() - b8_started_ns
                else:
                    if sampler is None:
                        assert circuit is not None
                        call_sampler = circuit.compile_sampler(seed=args.seed + telemetry["sample_call_count"])
                        packed = call_sampler.sample(shots=shots, bit_packed=True)
                    else:
                        packed = sampler.sample(shots=shots, bit_packed=True)
                    sample_elapsed_ns = time.perf_counter_ns() - sample_started_ns
                    b8_started_ns = time.perf_counter_ns()
                    data = packed.tobytes(order="C")
                    b8_elapsed_ns = time.perf_counter_ns() - b8_started_ns
            except Exception as error:
                _write_error(error)
                continue
            telemetry["sample_call_count"] += 1
            if sampler is None:
                telemetry["compile_count"] += 1
                telemetry["reference_build_count"] += 1
            result = struct.pack(
                "<QQQQ",
                request_id,
                telemetry["sample_call_count"],
                sample_elapsed_ns,
                b8_elapsed_ns,
            ) + data
            protocol.write_frame(sys.stdout.buffer, protocol.RESULT, result)
    finally:
        if executor is not None:
            executor.shutdown(wait=True)


if __name__ == "__main__":
    raise SystemExit(main())
