#!/usr/bin/env python3
"""Tests for planning/tools/m0_finish.py (FW-80.02 calibration and estimates, FW-80.03 schedule).

Run: python3 -I planning/tools/test_m0_finish.py
"""
from __future__ import annotations

import itertools
import pathlib
import random
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import m0_finish as mf  # noqa: E402

T0 = '2026-12-01T00:00:00Z'


def ts(h: float) -> str:
    return mf.iso(mf.parse_ts(T0) + h * 3600)


def row(i, title, status='closed', created=0.0, closed=None, est=None, deps=(), labels=('kind:code',),
        issue_type='task'):
    return {'id': i, 'title': title, 'status': status, 'created_at': ts(created),
            'closed_at': ts(closed) if closed is not None else None, 'estimated_minutes': est,
            'dependencies': [{'issue_id': i, 'depends_on_id': d, 'type': t} for d, t in deps],
            'labels': list(labels), 'issue_type': issue_type}


def est(name, i='-', res='agent', a=1.0, m=2.0, b=3.0, runs='', after='', basis='fixture'):
    return mf.Est(name, i, res, a, m, b, runs.split(), [x for x in after.split(',') if x], basis)


def graph_of(durs: dict[str, float], edges: list[tuple[str, str]], agent: set[str] | None = None):
    """durs: name -> duration; edges: (pred, succ)."""
    preds = {n: set() for n in durs}
    for p, s in edges:
        preds[s].add(p)
    order = mf.toposort(list(durs), preds)
    succs = {n: set() for n in durs}
    for n in durs:
        for p in preds[n]:
            succs[p].add(n)
    needs = {n: (agent is None or n in agent) for n in durs}
    return order, preds, succs, needs


def stepped_makespan(durs: dict[str, int], preds, needs, n_agents, prio) -> int:
    """Independent unit-step list scheduler with the same rule, for integer durations."""
    remaining = dict(durs)
    done, running, t = set(), {}, 0
    while len(done) < len(durs):
        for n in [x for x in running if remaining[x] == 0]:
            done.add(n)
            del running[n]
        for n in sorted(durs):    # zero-duration rows complete as soon as they are ready
            if n not in done and n not in running and remaining[n] == 0 and preds[n] <= done:
                done.add(n)
        changed = True
        while changed:
            changed = False
            for n in sorted(durs):
                if n not in done and n not in running and remaining[n] == 0 and preds[n] <= done:
                    done.add(n)
                    changed = True
        if len(done) == len(durs):
            break
        ready = [n for n in durs if n not in done and n not in running and preds[n] <= done]
        for n in ready:
            if not needs[n]:
                running[n] = True
        busy = sum(1 for n in running if needs[n])
        for n in sorted((n for n in ready if needs[n]), key=lambda n: prio[n]):
            if n_agents is None or busy < n_agents:
                running[n] = True
                busy += 1
        for n in running:
            remaining[n] -= 1
        t += 1
    return t


class Calibration(unittest.TestCase):
    def tracker(self):
        rows = {}
        # A blocker closing at hour 10; B created at 0, closes at 14, estimate 2 h: ready 10, ratio 2.
        rows['A'] = row('A', 'BD-900.01 a', created=0, closed=10, est=None)
        rows['R'] = row('R', 'BD-900.09 r', created=0, closed=30, est=None)
        rows['B'] = row('B', 'BD-900.02 b', created=0, closed=14, est=120, deps=[('A', 'blocks'), ('R', 'related')])
        for k in range(12):
            rows[f'K{k}'] = row(f'K{k}', f'BD-901.{k:02d} k', created=0, closed=1 + k, est=60, labels=('kind:record',))
        rows['O'] = row('O', 'BD-902.01 o', status='open', created=0, est=60)
        return rows

    def test_ready_time_waits_for_blocks_only(self):
        rows = self.tracker()
        self.assertEqual(mf.ready_time(rows['B'], rows), mf.parse_ts(ts(10)))

    def test_planted_related_edge_as_blocking_moves_ready_time(self):
        rows = self.tracker()
        planted = mf.ready_time(rows['B'], rows, edge_types=('blocks', 'related'))
        self.assertNotEqual(planted, mf.parse_ts(ts(10)), 'the fixture must tell a related edge from a blocking one')

    def test_ratio_and_censoring(self):
        rows = self.tracker()
        cal, _ = mf.calibration_rows(rows)
        b = [c for c in cal if c.id == 'B'][0]
        self.assertAlmostEqual(b.ratio, 2.0)
        cen = mf.censored_rows(rows, mf.parse_ts(ts(5)))
        self.assertEqual([(c[1], round(c[4], 6)) for c in cen], [('O', 5.0)])

    def test_owner_rulings_stay_out_of_the_agent_calibration(self):
        rows = self.tracker()
        rows['W'] = row('W', 'FW-1.01 w', created=0, closed=50, est=10, labels=('kind:owner-ruling',))
        rows['V'] = row('V', 'FW-1.02 v', status='open', created=0, est=10, labels=('kind:owner-ruling',))
        cal, excluded = mf.calibration_rows(rows)
        self.assertNotIn('W', [c.id for c in cal])
        self.assertEqual(excluded['excluded_kind'], 1)
        self.assertNotIn('V', [c[1] for c in mf.censored_rows(rows, mf.parse_ts(ts(60)))])

    def test_conformal_index(self):
        self.assertEqual(mf.conformal_index(41, '0.2'), 34)
        self.assertIsNone(mf.conformal_index(3, '0.2'))
        self.assertIsNone(mf.conformal_factor([1.0, 2.0, 3.0], '0.2'))
        self.assertEqual(mf.conformal_factor([float(x) for x in range(1, 42)], '0.2'), 34.0)

    def test_kaplan_meier_hand_computed(self):
        obs = [(1, True), (2, False), (3, True), (3, False), (4, True), (5, False)]
        curve = mf.kaplan_meier(obs)
        self.assertEqual([(t, n, d) for t, _, n, d in curve], [(1, 6, 1), (3, 4, 1), (4, 2, 1)])
        self.assertAlmostEqual(curve[0][1], 5 / 6)
        self.assertAlmostEqual(curve[1][1], 5 / 6 * 3 / 4)
        self.assertAlmostEqual(curve[2][1], 5 / 6 * 3 / 4 * 1 / 2)
        self.assertEqual(mf.km_quantile(curve, 0.5), 4)
        self.assertEqual(mf.km_quantile(curve, 0.3), 3)
        self.assertIsNone(mf.km_quantile(curve, 0.8))

    def test_adding_a_censored_observation_never_lowers_upper_quantiles(self):
        rng = random.Random(8002)
        for _ in range(300):
            obs = [(rng.choice([0.5, 1, 2, 3, 5, 8]), rng.random() < 0.7) for _ in range(rng.randint(3, 15))]
            more = obs + [(rng.choice([0.5, 1, 2, 3, 5, 8, 13]), False)]
            for p in (0.5, 0.8, 0.9):
                a, b = mf.km_quantile(mf.kaplan_meier(obs), p), mf.km_quantile(mf.kaplan_meier(more), p)
                a = float('inf') if a is None else a
                b = float('inf') if b is None else b
                self.assertGreaterEqual(b, a)

    def test_permuting_beads_changes_nothing(self):
        rows = self.tracker()
        now = mf.parse_ts(ts(40))
        text1, _ = mf.calibrate(rows, now, 'b3:x', 'r')
        items = list(rows.items())
        random.Random(1).shuffle(items)
        text2, _ = mf.calibrate(dict(items), now, 'b3:x', 'r')
        self.assertEqual(text1, text2)

    def test_planted_small_kind_refused_own_factor(self):
        with self.assertRaises(mf.Refusal):
            mf.own_factor([1.0] * 12, '0.2')
        _, summary = mf.calibrate(self.tracker(), mf.parse_ts(ts(40)), 'b3:x', 'r')
        self.assertEqual(summary['kinds']['record']['source'], 'pooled')

    def test_calibration_round_trip_and_source_check(self):
        rows = self.tracker()
        text, _ = mf.calibrate(rows, mf.parse_ts(ts(40)), 'b3:x', 'r')
        with tempfile.TemporaryDirectory(dir=_scratch()) as d:
            p = pathlib.Path(d) / 'c.toml'
            p.write_text(text)
            cal = mf.load_calibration(p)
            self.assertEqual(len(mf.check_calibration(cal, rows)), 13)

    def test_planted_creation_to_close_ratios_refused(self):
        rows = self.tracker()
        text, _ = mf.calibrate(rows, mf.parse_ts(ts(40)), 'b3:x', 'r')
        with tempfile.TemporaryDirectory(dir=_scratch()) as d:
            p = pathlib.Path(d) / 'c.toml'
            # B from creation: ready 0 instead of 10, ratio 7 instead of 2, labels unchanged.
            us = lambda h: mf.iso_us(mf.parse_ts(ts(h)))  # noqa: E731
            planted = text.replace(f'ready = "{us(10)}"\nclosed = "{us(14)}"\nratio = 2\n',
                                   f'ready = "{us(0)}"\nclosed = "{us(14)}"\nratio = 7\n')
            self.assertNotEqual(planted, text, 'the plant must change the file')
            p.write_text(planted)
            with self.assertRaisesRegex(mf.Refusal, 'calibration-source check'):
                mf.check_calibration(mf.load_calibration(p), rows)
            p.write_text(text.replace('source = "ready-to-close"', 'source = "creation-to-close"'))
            with self.assertRaisesRegex(mf.Refusal, 'not "ready-to-close"'):
                mf.check_calibration(mf.load_calibration(p), rows)


class Estimates(unittest.TestCase):
    def test_honest_rows_pass(self):
        self.assertEqual(mf.check_estimates([est('X'), est('RUN-A', res='machine'), est('Y', runs='A')], None, None),
                         [])

    def test_planted_m_greater_than_b_fails(self):
        p = mf.check_estimates([est('X', a=1, m=5, b=3)], None, None)
        self.assertTrue(any('least <= likely <= most' in x for x in p), p)

    def test_every_exit_required_open_bead_needs_a_row(self):
        rows = {'i1': row('i1', 'BD-1.01 x', status='open'), 'i2': row('i2', 'BD-1.02 y', status='open'),
                'i3': row('i3', 'BD-1.03 z', status='closed', closed=1)}
        cls = [{'bead': 'BD-1.01', 'id': 'i1', 'serves': 'row 1'}, {'bead': 'BD-1.02', 'id': 'i2', 'serves': 'none'},
               {'bead': 'BD-1.03', 'id': 'i3', 'serves': 'row 2'}]
        p = mf.check_estimates([], rows, cls)
        self.assertEqual(p, ['BD-1.01: exit-required and open, but no estimate row'])

    def test_planted_bead_without_estimate_refused_not_zero(self):
        rows = {'i1': row('i1', 'BD-1.01 x', status='open', deps=[('i2', 'blocks')]),
                'i2': row('i2', 'BD-1.02 y', status='open')}
        with self.assertRaisesRegex(mf.Refusal, 'without an estimate.*BD-1.02'):
            mf.build_graph([est('BD-1.01', 'i1')], rows)

    def test_planted_cycle_refused_and_named(self):
        rows = {'i1': row('i1', 'BD-1.01 x', status='open', deps=[('i2', 'blocks')]),
                'i2': row('i2', 'BD-1.02 y', status='open', deps=[('i1', 'blocks')])}
        with self.assertRaisesRegex(mf.Refusal, r'cycle: BD-1.0\d -> BD-1.0\d -> BD-1.0\d'):
            mf.build_graph([est('BD-1.01', 'i1'), est('BD-1.02', 'i2')], rows)

    def test_closed_rows_dropped_and_epics_wait_for_children(self):
        rows = {'e': row('e', 'BD-5 epic', status='open', issue_type='epic'),
                'c1': row('c1', 'BD-5.01 c', status='open', deps=[('e', 'parent-child')]),
                'c2': row('c2', 'BD-5.02 d', status='closed', closed=1, deps=[('e', 'parent-child')]),
                'x': row('x', 'BD-6.01 x', status='open', deps=[('e', 'blocks')])}
        g = mf.build_graph([est('BD-5', 'e', res='milestone', a=0, m=0, b=0), est('BD-5.01', 'c1'),
                            est('BD-5.02', 'c2'), est('BD-6.01', 'x')], rows)
        self.assertEqual(g.dropped_closed, ['BD-5.02'])
        self.assertEqual(g.preds['BD-5'], {'BD-5.01'})
        self.assertEqual(g.preds['BD-6.01'], {'BD-5'})


class Scheduling(unittest.TestCase):
    def run_fixed(self, durs, edges, n, agent=None):
        order, preds, succs, needs = graph_of(durs, edges, agent)
        prio = {k: (1, -mf.bottom_levels(order, succs, durs)[k], k) for k in durs}
        return mf.list_schedule(order, preds, succs, durs, needs, n, prio).makespan

    def test_chain_of_three_is_the_sum(self):
        self.assertEqual(self.run_fixed({'a': 2, 'b': 3, 'c': 4}, [('a', 'b'), ('b', 'c')], 1), 9)
        self.assertEqual(self.run_fixed({'a': 2, 'b': 3, 'c': 4}, [('a', 'b'), ('b', 'c')], 3), 9)

    def test_two_parallel_one_agent_sum_two_agents_max(self):
        self.assertEqual(self.run_fixed({'a': 2, 'b': 5}, [], 1), 7)
        self.assertEqual(self.run_fixed({'a': 2, 'b': 5}, [], 2), 5)

    def test_rows_without_agents_run_alongside(self):
        self.assertEqual(self.run_fixed({'o': 10, 'a': 2, 'b': 3}, [], 1, agent={'a', 'b'}), 10)

    def test_graham_anomaly_is_reported_not_fixed(self):
        durs = {f'T{i}': d for i, d in enumerate([3, 2, 2, 2, 4, 4, 4, 4, 9], start=1)}
        edges = [('T1', 'T9')] + [('T4', f'T{i}') for i in (5, 6, 7, 8)]
        order, preds, succs, needs = graph_of(durs, edges)
        prio = {f'T{i}': (1, i, f'T{i}') for i in range(1, 10)}   # Graham's list (T1, ..., T9)
        m3 = mf.list_schedule(order, preds, succs, durs, needs, 3, prio).makespan
        m4 = mf.list_schedule(order, preds, succs, durs, needs, 4, prio).makespan
        print(f'\nGraham 1969 anomaly fixture: 3 agents finish at {m3}, 4 agents at {m4}', file=sys.stderr)
        self.assertEqual((m3, m4), (12, 15))

    def test_event_driven_matches_independent_stepped_scheduler(self):
        rng = random.Random(8003)
        for _ in range(150):
            k = rng.randint(2, 9)
            durs = {f'n{i}': rng.randint(0, 5) for i in range(k)}
            edges = [(f'n{i}', f'n{j}') for i in range(k) for j in range(i + 1, k) if rng.random() < 0.3]
            agent = {n for n in durs if rng.random() < 0.8 and durs[n] > 0}
            order, preds, succs, needs = graph_of(durs, edges, agent)
            bl = mf.bottom_levels(order, succs, durs)
            prio = {n: (1, -bl[n], n) for n in durs}
            for n_agents in (1, 2, 3, None):
                got = mf.list_schedule(order, preds, succs, {x: float(v) for x, v in durs.items()}, needs, n_agents,
                                       prio).makespan
                self.assertEqual(got, stepped_makespan(durs, preds, needs, n_agents, prio), (durs, edges, n_agents))

    def test_unlimited_agents_give_the_longest_path(self):
        rng = random.Random(8004)
        for _ in range(100):
            k = rng.randint(1, 12)
            durs = {f'n{i}': rng.uniform(0, 10) for i in range(k)}
            edges = [(f'n{i}', f'n{j}') for i in range(k) for j in range(i + 1, k) if rng.random() < 0.25]
            order, preds, succs, needs = graph_of(durs, edges)
            ms = mf.list_schedule(order, preds, succs, durs, needs, None, {n: (1, 0, n) for n in durs}).makespan
            self.assertAlmostEqual(ms, mf.longest_path(order, preds, durs))

    def test_mean_preserving_widening_never_lowers_mean_finish(self):
        durs = {'a': 4.0, 'b': 3.0, 'c': 5.0, 'd': 2.0, 'e': 4.0}
        edges = [('a', 'c'), ('b', 'c'), ('b', 'd'), ('c', 'e'), ('d', 'e')]
        order, preds, succs, _ = graph_of(durs, edges)
        names = sorted(durs)

        def mean_finish(s):   # exact expectation over every sign pattern of +-s
            tot = 0.0
            for signs in itertools.product((-1, 1), repeat=len(names)):
                d = {n: durs[n] + s * sg for n, sg in zip(names, signs)}
                tot += mf.longest_path(order, preds, d)
            return tot / 2 ** len(names)

        vals = [mean_finish(s) for s in (0, 0.5, 1.0, 1.5, 2.0)]
        self.assertEqual(vals, sorted(vals))
        self.assertGreater(vals[-1], vals[0])

    def test_graham_bound_holds_on_random_schedules(self):
        rng = random.Random(8005)
        for _ in range(400):
            k = rng.randint(1, 14)
            durs = {f'n{i}': rng.uniform(0, 8) for i in range(k)}
            edges = [(f'n{i}', f'n{j}') for i in range(k) for j in range(i + 1, k) if rng.random() < 0.2]
            agent = {n for n in durs if rng.random() < 0.75}
            order, preds, succs, needs = graph_of(durs, edges, agent)
            prio = {n: (rng.randint(0, 1), rng.random(), n) for n in durs}
            for n_agents in (1, 2, 3, 5):
                ms = mf.list_schedule(order, preds, succs, durs, needs, n_agents, prio).makespan
                self.assertLessEqual(ms, mf.graham_bound(order, preds, durs, needs, n_agents) + 1e-9)

    def test_critical_sequence_ends_at_the_finish_and_starts_at_zero(self):
        durs = {'a': 2.0, 'b': 5.0, 'c': 1.0}
        order, preds, succs, needs = graph_of(durs, [('a', 'c')])
        s = mf.list_schedule(order, preds, succs, durs, needs, 1, {'a': (1, 0, 'a'), 'b': (1, 1, 'b'),
                                                                     'c': (1, 2, 'c')})
        # one agent: a (0-2), b (2-7), c (7-8); c waited for the agent b held, b for a.
        self.assertEqual(s.makespan, 8.0)
        self.assertEqual(s.critical, ['c', 'b', 'a'])


class Forecast(unittest.TestCase):
    def setUp(self):
        self.rows = {'i1': row('i1', 'BD-1.01 x', status='open'), 'i2': row('i2', 'BD-1.02 y', status='in_progress',
                     deps=[('i1', 'blocks')]), 'i3': row('i3', 'BD-1.03 z', status='open')}
        self.est = [est('BD-1.01', 'i1', a=1, m=2, b=4), est('BD-1.02', 'i2', a=1, m=1, b=3),
                    est('BD-1.03', 'i3', res='owner', a=0, m=5, b=20), est('RUN-A', res='machine', a=1, m=2, b=3),
                    est('BD-1.04', '-', runs='A', after='BD-1.02')]

    def test_same_seed_same_output_and_no_graham_violation(self):
        g = mf.build_graph(self.est, self.rows)
        a = mf.simulate(g, 'calibrated', [0.5, 1, 2, 4], 2, 300, 7)
        b = mf.simulate(g, 'calibrated', [0.5, 1, 2, 4], 2, 300, 7)
        self.assertEqual(a.finishes, b.finishes)
        self.assertEqual(a.graham_violations, 0)
        c = mf.simulate(g, 'calibrated', [0.5, 1, 2, 4], 2, 300, 8)
        self.assertNotEqual(a.finishes, c.finishes)

    def test_calibrated_model_is_primary_and_pert_the_comparison(self):
        g = mf.build_graph(self.est, self.rows)
        out = {'now': ts(0), 'deadline': mf.DEADLINE, 'deadline_h': 1000.0, 'agents': 2, 'seed': 1, 'runs': 10,
               'rows': len(g.names), 'dropped_closed': [], 'in_progress': ['BD-1.02'], 'calibration_n': 4,
               'primary': 'calibrated', 'sensitivity': {}, 'staffing_order': [], 'attempt_pass': 1.0,
               'retry_rows': [], 'stress': {},
               'littles_law': {'window_days': 14, 'arrivals': 1, 'closures': 2, 'arrival_rate': 0.1,
                               'closure_rate': 0.2, 'open': 3, 'days_if_arrivals_stop': 15.0,
                               'days_at_current_net_rate': 30.0},
               'models': {m: {'p_by_deadline': 1.0, 'mean_h': 1, 'median_h': 1, 'p90_h': 1, 'graham_violations': 0,
                              'top_criticality': []} for m in ('calibrated', 'pert')}}
        rep = mf.render_report(out, g, self.est, None, mf.parse_ts(ts(0)))
        self.assertIn('**Calibrated (primary)**', rep)
        self.assertIn('PERT(least, likely, most), for comparison', rep)
        self.assertNotIn('PERT (primary)', rep)

    def test_retry_row_is_zero_when_attempts_pass_and_geometric_otherwise(self):
        rows = {'i1': row('i1', 'BD-1.01 x', status='open')}
        e = [est('BD-1.01', 'i1', a=1, m=1, b=1), est('RETRY', res='retry', a=2, m=2, b=2),
             est('BD-1.02', '-', a=1, m=1, b=1, after='RETRY')]
        g = mf.build_graph(e, rows)
        sure = mf.simulate(g, 'pert', [1.0], 2, 200, 3, attempt_pass=1.0)
        self.assertEqual(set(sure.finishes), {1.0})
        half = mf.simulate(g, 'pert', [1.0], 2, 4000, 3, attempt_pass=0.5)
        mean_failures = (sum(half.finishes) / len(half.finishes) - 1.0) / 2.0
        self.assertAlmostEqual(mean_failures, 1.0, delta=0.1)   # E[F] = (1 - q) / q = 1
        with self.assertRaises(mf.Refusal):
            mf.simulate(g, 'pert', [1.0], 2, 1, 3, attempt_pass=0.0)

    def test_in_progress_rows_start_first(self):
        g = mf.build_graph(self.est, self.rows)
        self.assertEqual(g.in_progress, {'BD-1.02'})
        self.assertEqual(g.preds['BD-1.04'], {'RUN-A', 'BD-1.02'})


def _scratch() -> str:
    for c in ('/Volumes/SANDISK_SSD/tmp', tempfile.gettempdir()):
        if pathlib.Path(c).is_dir():
            return c
    return '.'


if __name__ == '__main__':
    unittest.main(verbosity=1)
