#!/usr/bin/env python3
"""Write the bead partitions for one beads round (planning/beads/BEADS_BRIEF.md).

Usage:
  python3 -I planning/beads/make_partitions.py PLAN ROUND AGENT1 AGENT2 AGENT3 AGENT4 [--map TSV] [--out DIR]

The plan's §56.2–§56.5 rows, in table order, form four fixed partitions:
  P1 = week 1 and M0 (§56.2, §56.3); P2 = the first half of M1 (§56.4); P3 = its second half; P4 = M2 (§56.5).
In round 1, AGENTk gets Pk. In round n, AGENTk gets P((k + n - 2) mod 4 + 1), so in consecutive rounds the agent in
slot k sees a partition the agent in slot k did not see in the previous round. Assign agents to slots so that no
agent polishes a partition it wrote.

Each file planning/beads/partitions/R<ROUND>_<AGENT>.txt holds one line per bead, `BD-NNN<TAB>br-id`, from
docs/delivery/bead_map.tsv (or --map). A bead missing from the map is an error: run the import first. --out writes
the files to another directory (for a dry run).
"""
import sys
from pathlib import Path

sys.dont_write_bytecode = True
REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / 'planning' / 'tools'))
from plan_beads_parse import load  # noqa: E402


def main(plan, rnd, agents, map_path, out):
    _, rows, bad, _, _ = load(plan)
    if bad:
        sys.exit(f'malformed bead rows: {bad[:5]}')
    mp = {}
    for line in Path(map_path).read_text().splitlines():
        if line and not line.startswith('#'):
            bd, brid = line.split('\t')
            mp[bd] = brid
    missing = [r['id'] for r in rows if r['id'] not in mp]
    if missing:
        sys.exit(f'beads missing from bead_map.tsv: {missing[:10]}; run the import first')
    m1 = [r for r in rows if r['sec'] == '56.4']
    half = (len(m1) + 1) // 2
    parts = [
        [r for r in rows if r['sec'] in ('56.2', '56.3')],
        m1[:half],
        m1[half:],
        [r for r in rows if r['sec'] == '56.5'],
    ]
    assert sum(map(len, parts)) == len(rows)
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    for k, agent in enumerate(agents, 1):
        pk = (k + rnd - 2) % 4
        f = out / f'R{rnd}_{agent}.txt'
        f.write_text(''.join(f"{r['id']}\t{mp[r['id']]}\n" for r in parts[pk]))
        print(f'{f}: P{pk + 1}, {len(parts[pk])} beads, {parts[pk][0]["id"]} … {parts[pk][-1]["id"]}')


if __name__ == '__main__':
    argv = sys.argv[1:]
    opts = {'--map': str(REPO / 'docs' / 'delivery' / 'bead_map.tsv'),
            '--out': str(REPO / 'planning' / 'beads' / 'partitions')}
    for flag in list(opts):
        if flag in argv:
            k = argv.index(flag)
            opts[flag] = argv[k + 1]
            del argv[k:k + 2]
    if len(argv) != 6:
        sys.exit(__doc__)
    main(argv[0], int(argv[1]), argv[2:6], opts['--map'], opts['--out'])
