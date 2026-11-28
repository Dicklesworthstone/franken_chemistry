#!/usr/bin/env python3
"""Build a manifest of proposed plan fixes from audit/review files and detect overlaps. Read-only.

usage: python3 -I fix_manifest.py PLAN OUT_JSON REVIEW.md [REVIEW.md ...]

For each finding (a '### <ID>' heading, ID = R3XA-Vn-NN or R<n>-<who>-NN, n >= 4), collect fenced blocks.
 - audit style: a block is OLD if its fence info is 'old' or the nearest preceding non-empty line
   mentions Old/Exact old/Current/Replace; NEW likewise for New/Exact new/With/Insert.
 - diff style (fence info 'diff'): '-' lines are old text, '+' lines new; context lines are both.
Each OLD block is located in the plan (exact substring); the manifest records line spans.
Overlap = two findings whose OLD spans share a plan line.
"""
import json, re, sys
from collections import defaultdict

ID = re.compile(r'^#{3,4}\s+`?((?:R3XA-V\d-\d{2})|(?:R[4-9]-[a-z]+_\d-\d{2}))`?')
SEV = re.compile(r'\b(Critical|High|Medium|Low)\b', re.I)


def blocks(lines):
    i = 0
    while i < len(lines):
        m = re.match(r'^(\s*)```(\w*)\s*$', lines[i])
        if m:
            info = m.group(2).lower()
            j = i + 1
            while j < len(lines) and not re.match(r'^\s*```\s*$', lines[j]):
                j += 1
            k = i - 1
            while k >= 0 and not lines[k].strip():
                k -= 1
            lead = lines[k] if k >= 0 else ''
            yield i, info, lead, lines[i + 1:j]
            i = j + 1
        else:
            i += 1


def label(info, lead):
    if info in ('old', 'new', 'diff'):
        return info
    l = lead.lower()
    if re.search(r'\bold\b|^\**edit \d|current text|exact current|replace\b(?! with)', l):
        return 'old'
    if re.search(r'\bnew\b|replacement|insert|^with\b|replace with', l):
        return 'new'
    return '?'


def main(plan_path, out, reviews):
    plan = open(plan_path, encoding='utf-8').read()
    nl = [0]
    for idx, ch in enumerate(plan):
        if ch == '\n':
            nl.append(idx + 1)
    import bisect

    def line_of(off):
        return bisect.bisect_right(nl, off)

    findings = []
    for rv in reviews:
        lines = open(rv, encoding='utf-8').read().split('\n')
        cur = None
        sections = []
        for n, l in enumerate(lines):
            m = ID.match(l)
            if m:
                cur = {'id': m.group(1), 'src': rv.split('/')[-1], 'start': n, 'head': l}
                sections.append(cur)
            if cur is not None:
                cur['end'] = n
        for s in sections:
            body = lines[s['start']:s['end'] + 1]
            sev = SEV.search(s['head'])
            f = {'id': s['id'], 'src': s['src'], 'severity': sev.group(1).title() if sev else '?',
                 'title': s['head'][:200], 'old': [], 'unlocated': [], 'unlabelled': 0}
            for _, info, lead, blk in blocks(body):
                lab = label(info, lead)
                if lab == 'diff':
                    olds = [x[1:] for x in blk if x.startswith('-') and not x.startswith('---')]
                    # locate each '-' line individually (diff hunks may be non-contiguous)
                    for o in olds:
                        if len(o.strip()) < 12:
                            continue
                        p = plan.find(o)
                        if p < 0:
                            f['unlocated'].append(o[:120])
                        else:
                            a = line_of(p)
                            f['old'].append([a, a, plan.count(o)])
                elif lab == 'old':
                    t = '\n'.join(blk)
                    if not t.strip():
                        continue
                    p = plan.find(t)
                    if p < 0:
                        # fall back to the longest line of the block
                        ln = max(blk, key=len)
                        p = plan.find(ln)
                        if p < 0:
                            f['unlocated'].append(t[:120])
                            continue
                        t = ln
                    a = line_of(p)
                    b = line_of(p + len(t) - 1) if t else a
                    f['old'].append([a, b, plan.count(t)])
                elif lab == '?':
                    f['unlabelled'] += 1
            findings.append(f)
    # overlaps
    owner = defaultdict(set)
    for f in findings:
        for a, b, _ in f['old']:
            for x in range(a, b + 1):
                owner[x].add(f['id'])
    pairs = defaultdict(set)
    for x, ids in owner.items():
        if len(ids) > 1:
            for i in ids:
                for j in ids:
                    if i < j:
                        pairs[(i, j)].add(x)
    json.dump({'findings': findings,
               'overlaps': [{'a': a, 'b': b, 'lines': sorted(v)} for (a, b), v in sorted(pairs.items())]},
              open(out, 'w'), indent=1)
    sev = defaultdict(int)
    for f in findings:
        sev[(f['src'], f['severity'])] += 1
    print('findings', len(findings))
    for k in sorted(sev):
        print(' ', k, sev[k])
    print('blocks located', sum(len(f['old']) for f in findings),
          '| unlocated', sum(len(f['unlocated']) for f in findings),
          '| unlabelled', sum(f['unlabelled'] for f in findings),
          '| non-unique', sum(1 for f in findings for o in f['old'] if o[2] != 1))
    print('no located old text:', [f['id'] for f in findings if not f['old']])
    print('overlapping pairs', len(pairs))
    for (a, b), v in sorted(pairs.items()):
        print(f'  {a} x {b}: lines {sorted(v)[:6]}')


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2], sys.argv[3:])
