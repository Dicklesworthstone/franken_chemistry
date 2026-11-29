#!/usr/bin/env python3
"""Plan coverage by the br bead set (planning/beads/DECOMPOSE_BRIEF.md, "After decomposition").

Every numbered plan subsection (a heading `N.M`, cited as §N.M) and every ID defined in Appendix K must be named by
some bead: in its title, body, acceptance criteria or notes. A subsection counts as named when §N.M or a deeper
§N.M.K appears. Anything that implies no work is exempted, with a reason, in planning/beads/COVERAGE_EXEMPT.tsv
(`ref<TAB>reason`; a ref is `§N.M` or an ID).

Usage: bead_coverage.py PLAN.md [--list]   # exit 1 while anything is uncovered and unexempted
"""
import json
import re
import sys
from collections import Counter
from pathlib import Path

sys.dont_write_bytecode = True
REPO = Path(__file__).resolve().parents[2]
args = [a for a in sys.argv[1:] if not a.startswith('--')]
listing = '--list' in sys.argv
if len(args) != 1:
    sys.exit(__doc__)
lines = Path(args[0]).read_text().split('\n')

secs = []
for line in lines:
    m = re.match(r'^#{2,5} +(\d+\.\d+)\b', line)
    if m and m.group(1) not in secs:
        secs.append(m.group(1))
k_start = next(i for i, l in enumerate(lines) if l.startswith('## Appendix K'))
ids = []
for line in lines[k_start:]:
    m = re.match(r'^\| ([A-Za-z0-9.\-]+) \|', line)
    if m and m.group(1) not in ('ID', '---') and m.group(1) not in ids:
        ids.append(m.group(1))

issues = [json.loads(l) for l in (REPO / '.beads' / 'issues.jsonl').read_text().splitlines() if l.strip()]
text = '\n'.join('\n'.join(str(i.get(k) or '') for k in ('title', 'description', 'acceptance_criteria', 'notes'))
                 for i in issues)
cited_secs = set(re.findall(r'§(\d+\.\d+)(?![\d])', text)) | set(re.findall(r'§(\d+\.\d+)\.\d', text))
words = set(re.findall(r'[A-Za-z0-9][A-Za-z0-9.\-]*[A-Za-z0-9]', text))

ex_file = REPO / 'planning' / 'beads' / 'COVERAGE_EXEMPT.tsv'
exempt = {}
if ex_file.exists():
    for line in ex_file.read_text().splitlines():
        if line and not line.startswith('#'):
            ref, _, reason = line.partition('\t')
            exempt[ref.strip()] = reason.strip()
bad_ex = [r for r, why in exempt.items() if not why]


def family(i):
    return i.split('-')[0] if '-' in i else i


unc_secs = [s for s in secs if s not in cited_secs and f'§{s}' not in exempt]
unc_ids = [i for i in ids if i not in words and i not in exempt]
fam_total, fam_unc = Counter(family(i) for i in ids), Counter(family(i) for i in unc_ids)
print(f'issues read: {len(issues)}')
print(f'subsections: {len(secs)}; named by a bead {len(secs) - len(unc_secs) - sum(1 for s in secs if f"§{s}" in exempt and s not in cited_secs)}; '
      f'exempt {sum(1 for s in secs if f"§{s}" in exempt and s not in cited_secs)}; uncovered {len(unc_secs)}')
print(f'Appendix K IDs: {len(ids)}; uncovered {len(unc_ids)} — by family: ' +
      ', '.join(f'{f} {fam_unc[f]}/{fam_total[f]}' for f in sorted(fam_total) if fam_unc[f]))
if bad_ex:
    print(f'exemptions without a reason: {bad_ex[:10]}')
if listing:
    print('uncovered subsections: ' + ' '.join(f'§{s}' for s in unc_secs))
    print('uncovered IDs: ' + ' '.join(unc_ids))
sys.exit(1 if unc_secs or unc_ids or bad_ex else 0)
