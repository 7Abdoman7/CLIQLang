"""Statistical checks for the randomness the exact replay cannot pin down (ADR-005).

Runs a build (default: the Rust binary) many times, parses measured values and shot tables,
and checks them against the exact quantum probabilities within 5 standard deviations.
Usage: python3 rust/stat/stat_check.py [command ...]   e.g. java -jar target/CLIQ-1.0.0-cli.jar
"""
import math, os, re, subprocess, sys, tempfile

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
CMD = sys.argv[1:] or [os.path.join(ROOT, "rust/app/target/release/cliq-1-0-0-cli")]
ANSI = re.compile(r"\x1b\[[0-9;]*m")


def run(prog, stdin):
    with tempfile.TemporaryDirectory() as d:
        open(os.path.join(d, "c.cliq"), "w").write(prog)
        out = subprocess.run(CMD + ["c.cliq"], input=stdin, capture_output=True, text=True, cwd=d, timeout=120).stdout
    return ANSI.sub("", out)


def table(out):
    rows = re.findall(r"^\s+([01]+)\s+(\d+)\s+([\d.]+)\s*$", out, re.M)
    return {k: int(v) for k, v, _ in rows}


def check(name, observed, n, p):
    sd = math.sqrt(n * p * (1 - p)) or 1e-9
    ok = abs(observed - n * p) <= 5 * sd + (0 if 0 < p < 1 else 0)
    print(f"{'ok  ' if ok else 'FAIL'} {name}: {observed}/{n} expected {n*p:.1f} (±{5*sd:.1f})")
    return ok


results = []
# 1. Bell + MEASURE, shots path with mid-circuit measurement (random in the original)
out = table(run("H [] [0]\nX [0] [1]\nMEASURE [0,1]\n", "run 2000\nexit\n"))
results.append(check("bell shots '00'", out.get("00", 0), 2000, 0.5))
results.append(check("bell shots '11'", out.get("11", 0), 2000, 0.5))
results.append(out.get("01", 0) == 0 and out.get("10", 0) == 0)
print("ok  " if results[-1] else "FAIL", "bell never 01/10")

# 2. Ry(pi/3): P(1) = sin^2(pi/6) = 0.25, large shots (parallel path in the original)
out = table(run("Ry(pi/3) [] [0]\n", "run 4000\nexit\n"))
results.append(check("Ry(pi/3) '1'", out.get("1", 0), 4000, 0.25))

# 3. Small shot counts (legacy path), aggregated over repeats
tot1 = 0
reps = 60
for _ in range(reps):
    t = table(run("H [] [0]\n", "run 10\nexit\n"))
    tot1 += t.get("1", 0)
results.append(check("H run 10 x60 '1'", tot1, 10 * reps, 0.5))

# 4. Stepping MEASURE after H: measured value uniform
ones = 0
reps = 150
for _ in range(reps):
    o = run("H [] [0]\nMEASURE [0]\n", "f\nf\nexit\n")
    m = re.search(r"Measured qubit \[0\] = ([01])", o)
    ones += int(m.group(1))
results.append(check("H;MEASURE value=1 x150", ones, reps, 0.5))

# 5. Collapse consistency: after MEASURE the state is a single basis state, and a repeat agrees
agree = 0
for _ in range(40):
    o = run("H [] [0]\nMEASURE [0]\nMEASURE [0]\n", "run\nexit\n")
    v = re.findall(r"Measured qubit \[0\] = ([01])", o)
    agree += len(v) == 2 and v[0] == v[1]
results.append(agree == 40)
print("ok  " if results[-1] else "FAIL", f"repeat MEASURE agrees {agree}/40")

# 6. Entanglement: Bell then MEASURE [0], then MEASURE [1] must agree
agree = 0
for _ in range(40):
    o = run("H [] [0]\nX [0] [1]\nMEASURE [0]\nMEASURE [1]\n", "run\nexit\n")
    v = re.findall(r"Measured qubit \[(\d)\] = ([01])", o)
    agree += len(v) == 2 and v[0][1] == v[1][1]
results.append(agree == 40)
print("ok  " if results[-1] else "FAIL", f"Bell measurements agree {agree}/40")

# 7. Feed-forward: H; MEASURE [0]; if [0] == 1: X [] [1]  -> qubit 1 always copies qubit 0
agree = 0
ones = 0
reps = 60
for _ in range(reps):
    o = run("H [] [0]\nMEASURE [0]\nif [0] == 1:\nX [] [1]\nend\nMEASURE [1]\n", "run\nexit\n")
    v = dict(re.findall(r"Measured qubit \[(\d)\] = ([01])", o))
    agree += v.get("0") == v.get("1") and "0" in v
    ones += v.get("0") == "1"
results.append(agree == reps)
print("ok  " if results[-1] else "FAIL", f"if-feed-forward copies {agree}/{reps}")
results.append(check("feed-forward first outcome=1 x60", ones, reps, 0.5))

# 8. Same circuit through shots: only 00 and 11, about half each
out = table(run("H [] [0]\nMEASURE [0]\nif [0] == 1:\nX [] [1]\nend\nMEASURE [1]\n", "run 2000\nexit\n"))
results.append(out.get("01", 0) == 0 and out.get("10", 0) == 0)
print("ok  " if results[-1] else "FAIL", "feed-forward shots only 00/11")
results.append(check("feed-forward shots '11'", out.get("11", 0), 2000, 0.5))

# 9. while: repeat H;MEASURE until the outcome is 1 -> always ends with qubit 0 measured as 1
ok9 = 0
reps = 40
for _ in range(reps):
    o = run("X [] [1]\nMEASURE [1]\nwhile [0] == 0:\nH [] [0]\nMEASURE [0]\nend\n", "frun\nshow 0\nexit\n")
    ok9 += bool(re.search(r"\|1>\s+1\.000000", o))
results.append(ok9 == reps)
print("ok  " if results[-1] else "FAIL", f"while-until-one ends in 1: {ok9}/{reps}")

# 10. Noisy shots (handled by the original; needs a MEASURE, else its optimized path throws):
# BITFLIP 0.3 after X: P(read 0) = 0.3
out = table(run("NOISE BITFLIP = 0.3\nX [] [0]\nMEASURE [0]\n", "run 2000\nexit\n"))
results.append(check("bitflip shots '0'", out.get("0", 0), 2000, 0.3))

sys.exit(0 if all(results) else 1)
