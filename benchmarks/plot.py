#!/usr/bin/env python3
"""Plots results.json from run.py: runtime and peak memory against qubit count.

    benchmarks/.venv/bin/python benchmarks/plot.py [results_dir]

Writes, into results_dir/plots:
  runtime_<workload>.png   end-to-end wall time per process (solid) and in-process
                           simulation time (dashed: the Python tools' own timers, and the
                           time CLIQ's `frun` reports); log scale
  memory.png               peak RSS per process for every workload; log scale
"""

import json
import os
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
STYLE = {  # one fixed colour and marker per tool, in every figure
    "cliq": ("#d1495b", "o"),
    "cliq-json": ("#8c2d3a", "X"),
    "cliq-json-nostate": ("#e07a8a", "P"),
    "cliq-json-2.1.0": ("#bbbbbb", "x"),  # --json before the fix, kept for comparison
    "qiskit-aer": ("#2e86ab", "s"),
    "cirq": ("#7a7a7a", "^"),
    "qsim": ("#edae49", "D"),
    "qulacs": ("#3c896d", "v"),
}


def series(runs, workload, tool, key):
    pts = [(r["qubits"], r[key]) for r in runs
           if r["workload"] == workload and r["tool"] == tool and r["status"] == "ok"
           and r.get(key) is not None]
    return sorted(pts)


def timeouts(runs, workload, tool):
    return [r["qubits"] for r in runs if r["workload"] == workload and r["tool"] == tool
            and r["status"].startswith("timeout")]


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, "results")
    with open(os.path.join(out, "results.json")) as f:
        data = json.load(f)
    runs, machine = data["runs"], data["machine"]
    workloads = list(dict.fromkeys(r["workload"] for r in runs))
    tools = list(dict.fromkeys(r["tool"] for r in runs))
    sizes = sorted({r["qubits"] for r in runs})
    pdir = os.path.join(out, "plots")
    os.makedirs(pdir, exist_ok=True)
    note = (f"{machine.get('cpu', '')}, {machine.get('threads')} thread(s), "
            f"median of {machine.get('repeats')} runs")

    for wl in workloads:
        fig, ax = plt.subplots(figsize=(7.5, 5))
        for tool in tools:
            color, marker = STYLE.get(tool, ("black", "x"))
            pts = series(runs, wl, tool, "wall_s_median")
            if pts:
                ax.plot(*zip(*pts), marker=marker, color=color, label=f"{tool} (process)")
            sim = series(runs, wl, tool, "sim_s_median")
            if sim:
                ax.plot(*zip(*sim), marker=marker, color=color, linestyle="--", alpha=0.6,
                        markerfacecolor="none", label=f"{tool} (simulate only)")
            for n in timeouts(runs, wl, tool):
                ax.axvline(n, color=color, linestyle=":", alpha=0.5)
                ax.annotate(f"{tool} timeout", (n, ax.get_ylim()[1]), rotation=90,
                            fontsize=7, color=color, va="top", ha="right")
        ax.set_yscale("log")
        ax.set_xticks(sizes)
        ax.set_xlabel("qubits")
        ax.set_ylabel("seconds (log)")
        ax.set_title(f"{wl}: runtime vs qubits")
        ax.text(0.01, 0.99, note, transform=ax.transAxes, fontsize=7, va="top", color="#555")
        ax.grid(True, which="both", alpha=0.25)
        ax.legend(fontsize=7, ncol=2, loc="lower right")
        fig.tight_layout()
        fig.savefig(os.path.join(pdir, f"runtime_{wl}.png"), dpi=130)
        plt.close(fig)

    fig, axes = plt.subplots(1, len(workloads), figsize=(4.2 * len(workloads), 4.2),
                             sharey=True)
    if len(workloads) == 1:
        axes = [axes]
    for ax, wl in zip(axes, workloads):
        for tool in tools:
            color, marker = STYLE.get(tool, ("black", "x"))
            pts = series(runs, wl, tool, "max_rss_mb_median")
            if pts:
                ax.plot(*zip(*pts), marker=marker, color=color, label=tool)
        ax.set_yscale("log")
        ax.set_xticks(sizes)
        ax.set_title(wl)
        ax.set_xlabel("qubits")
        ax.grid(True, which="both", alpha=0.25)
    axes[0].set_ylabel("peak RSS per process, MB (log)")
    axes[-1].legend(fontsize=8)
    fig.suptitle("Peak memory vs qubits (whole process, /usr/bin/time max RSS)", fontsize=10)
    fig.tight_layout()
    fig.savefig(os.path.join(pdir, "memory.png"), dpi=130)
    plt.close(fig)
    print(f"wrote plots to {pdir}")


if __name__ == "__main__":
    main()
