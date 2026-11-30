# Checklist: PRP cycle 1 amendments that every bead must carry

PRP cycle 1 amended three rules that apply across the whole bead set. Its integration changed the plan but did not
carry the rules into every child, so the polishing rounds keep finding beads that quote the old text or omit the new
duty. Check each family against these three rules, quoting the plan's live text, not this summary.

1. **§48.2, conformance entries** (plan "Gates live in the crate under test"). The `CONTRACT.md` conformance list has
   "one entry per gate arm or rule, naming its id, its planted defect where it has one, and its test names, written by
   the bead that runs that arm". So:
   - the child that runs a gate arm writes that arm's entry;
   - the entry's content is fixed by §48.2, so a `[U]` default for the entry form, or one narrower than §48.2, is
     wrong;
   - a local test reads the entry back; `xtask check-contracts` checks the headings (§44.5), not the entry content;
   - a child that quotes the pre-amendment fragment "(`tests/` plus the `CONTRACT.md` conformance list)" without the
     rest now quotes the live sentence.
2. **§56.0 rule 3, property tests.** "a property test over random inputs states its generator and case count, logs
   its seed in `inputs`, and prints the seed of a failing case". Every such test names its generator, a case count,
   the seed in `inputs` and the failing-seed print, with an acceptance item. The plan names no default case count;
   PRP cycle 2 decides that (log `ROUND_8_cc_p11.md`, P-R8-3). Until then, keep each existing `[U]` default as written,
   and give a new `[U]` count the default of its siblings in the same family.
3. **§54.0 rule 7, kill records.** "until a kill has a registered policy, its §51.1 fallback is that policy: a fired
   kill records the fallback's action (`Stop`, or `Shelve` where the fallback keeps the design with re-entry
   criteria, §54.9) and a kill that does not fire records `Continue`". So no kill record leaves its portfolio action
   "not yet decided", "[U]" or bare "use the §51.1 fallback".

A search for these patterns is noisy: citation lists such as "§48.2 (INV-VV-80, conformance list)" are not residue.
Judge each hit in context.
