#!/bin/bash
# Re-record cases from the Rust build into rust/app-cases without wiping it.
# usage: rerecord.sh failing.txt new_cases.jsonl   (either may be /dev/null)
# Records into a scratch repo, then copies the cases and their digests over. A case keeps its
# environment (`env.add.*` in its .toml), such as the CLIQ_SEED of one with random measurements.
set -e
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
FAIL="$1"; NEW="$2"; SCR=/tmp/recrepo
rm -rf $SCR/rust/app-cases; mkdir -p $SCR/rust
python3 - "$ROOT" "$FAIL" "$NEW" "$SCR" <<'PY'
import json,re,os,sys
root,fail,new,scr=sys.argv[1:5]
rows=[]
for n in [l.strip() for l in open(fail) if l.strip()]:
    d=f'{root}/rust/app-cases/{n}'
    toml=open(d+'.toml').read()
    args=json.loads(re.search(r'^args = (\[.*\])$',toml,re.M).group(1))
    env=dict(re.findall(r'^env\.add\.(\w+) = "(.*)"$',toml,re.M))
    files={}
    for r,_,fs in os.walk(d+'.in'):
        for f in fs:
            p=os.path.join(r,f); files[os.path.relpath(p,d+'.in')]=open(p).read()
    stdin=open(d+'.stdin').read() if os.path.exists(d+'.stdin') else ''
    rows.append({"name":n,"args":args,"stdin":stdin,"env":env,"files":files})
rows+=[json.loads(l) for l in open(new) if l.strip()]
open(scr+'/rr.jsonl','w').write('\n'.join(json.dumps(r) for r in rows)+'\n')
PY
# Record through a copy named like the docs name and with the saved normalizers, so the
# stored files need no editing afterwards and their digests stay valid for replay.
mkdir -p $SCR/bin; cp $ROOT/rust/app/target/release/cliq $SCR/bin/cliq-1.0.0-cli
(cd $SCR && rust-anything app record . --inputs rr.jsonl --no-traps --name cliq-1.0.0-cli \
  --normalize 'elapsed=Time elapsed: [0-9.]+ ms \([0-9.]+ s\)' \
  --normalize 'jlinedate=[A-Z][a-z]{2} [0-9]{2}, [0-9]{4} [0-9]{1,2}:[0-9]{2}:[0-9]{2} [AP]M' \
  -- bin/cliq-1.0.0-cli >/dev/null 2>&1)
S=$SCR/rust/app-cases
for n in $(ls $S | grep '\.toml$' | grep -v '^rust-anything' | sed 's/\.toml//'); do
  rm -rf $ROOT/rust/app-cases/$n.in $ROOT/rust/app-cases/$n.stdin $ROOT/rust/app-cases/$n.stdout $ROOT/rust/app-cases/$n.stderr $ROOT/rust/app-cases/$n.toml
  cp -r $S/$n.* $ROOT/rust/app-cases/
done
python3 - "$ROOT" "$FAIL" "$NEW" "$S" <<'PY'
import json,sys
root,fail,new,scr=sys.argv[1:5]
p=root+'/rust/app-cases/rust-anything.json'
d=json.load(open(p))
names=[json.loads(l)['name'] for l in open(new) if l.strip()]
d['recorded']+=[n for n in names if n not in d['recorded']]
json.dump(d,open(p,'w'),indent=2); open(p,'a').write('\n')
p=root+'/rust/app-cases/rust-anything.cases.json'
c=json.load(open(p))
# keep the digests app record wrote, so replay still checks these cases strictly
c['cases'].update(json.load(open(scr+'/rust-anything.cases.json'))['cases'])
json.dump(c,open(p,'w'),indent=2); open(p,'a').write('\n')
PY
echo recorded
