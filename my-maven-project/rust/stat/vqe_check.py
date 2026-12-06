import numpy as np, random, subprocess, json, os, sys, tempfile
"""VQE physics check for the Rust build (rust/app/src/native/vqe.rs).

Random Pauli Hamiltonians on 2-9 qubits and a hardware-efficient ansatz. For each run:
  1. the reference energy the program prints must equal numpy's lowest eigenvalue;
  2. the optimised energy must not undercut it (the variational principle).
The gap between them is printed: it is the ansatz's reach, not an error.

usage: python3 rust/stat/vqe_check.py [seed] [trials] [binary]
"""
import os
R=sys.argv[3] if len(sys.argv)>3 else os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","app","target","release","cliq-1-0-0-cli")
P={'I':np.eye(2),'X':np.array([[0,1],[1,0]]),'Y':np.array([[0,-1j],[1j,0]]),'Z':np.diag([1,-1])}
def mat(n,terms):
    H=np.zeros((2**n,2**n),complex)
    for c,ops in terms:
        m=np.array([[1]],complex)
        d=dict((q,p) for p,q in ops)
        for q in range(n): m=np.kron(m,P[d.get(q,'I')])
        H+=c*m
    return H
def run(n,terms,layers=2):
    lines=[]
    for l in range(layers):
        for q in range(n): lines.append(f"Ry(@) [] [{q}]"); lines.append(f"Rz(@) [] [{q}]")
        for q in range(n-1): lines.append(f"X [{q}] [{q+1}]")
    d=tempfile.mkdtemp(); open(d+"/c.cliq","w").write("\n".join(lines)+"\n")
    ham=" + ".join(f"{c:.4f}*"+"*".join(f"{p}{q}" for p,q in ops) if ops else f"{c:.4f}*I" for c,ops in terms)
    r=subprocess.run([R,"c.cliq","--vqe"],input=f"{ham}\n200\n500\nout.json\n",capture_output=True,text=True,cwd=d)
    if not os.path.exists(d+"/out.json"):
        return None,r
    j=json.load(open(d+"/out.json"))
    return j,r
random.seed(int(sys.argv[1]) if len(sys.argv)>1 else 1)
bad=0
for trial in range(int(sys.argv[2]) if len(sys.argv)>2 else 12):
    n=random.choice([2,3,4,5,8,9])
    terms=[]
    for _ in range(random.randint(2,6)):
        k=random.randint(0,min(3,n)); qs=random.sample(range(n),k)
        terms.append((round(random.uniform(-2,2),4),[(random.choice("XYZ"),q) for q in qs]))
    # hamiltonian parse uses truncated coeff: use rounded
    H=mat(n,terms); assert np.allclose(H,H.conj().T)
    ev=np.linalg.eigvalsh(H)[0]
    j,r=run(n,terms)
    if j is None:
        only_identity=all(not ops for _,ops in terms)
        print("no result file:",("expected, identity-only Hamiltonian" if only_identity else "UNEXPECTED "+r.stdout[-200:]+r.stderr[-200:]))
        bad+= (not only_identity)
        continue
    ok_ref=abs(j["analytical_energy"]-ev)<1e-7
    ok_var=j["optimized_energy"]>=ev-1e-8
    print(n,len(terms),f"ref {j['analytical_energy']:.6f} numpy {ev:.6f} opt {j['optimized_energy']:.6f} gap {j['optimized_energy']-ev:.2e}","REFOK" if ok_ref else "REF-WRONG","VAR-OK" if ok_var else "VAR-VIOLATED")
    bad+= (not ok_ref) or (not ok_var)
print("bad",bad)
sys.exit(1 if bad else 0)
