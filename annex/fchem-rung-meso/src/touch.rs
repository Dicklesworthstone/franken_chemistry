//! How much heat one foam layer takes up from skin, and how much of it by melting (fc-bd-001-aibjf).
//!
//! The layer touches skin of constant temperature through a contact resistance. Its back is insulated. Each cell carries
//! the enthalpy `c·T` plus a transition term. The default term rises evenly from onset to end. A `ScannedLayer`
//! uses the area under the supplied excess heat capacity. A `PairContact` compares two arrangements of
//! a binary core with sharp transitions. All assume instantaneous response on heating.
//! Heat moves between cells by their temperatures at the start of a time step, so
//! what leaves one cell enters the next, and no heat is lost.
//!
//! The steps are so short that no cell can overshoot its neighbours. The error in time then falls with the square of the
//! cell size, like the error in space, and the difference between cell sizes covers both. In a short time heat reaches only
//! the front of a thick layer, so only this part is divided into cells.
//!
//! Results are Estimated. `docs/delivery/BD-554/slab.py` solves the same equations with implicit steps, and
//! `tests/touch.rs` compares the two.

mod pair;
mod scan;

pub use pair::{CoreLayer, PairContact};
pub use scan::ScannedLayer;

/// One foam layer in SI units, with temperatures in °C.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub thickness_m: f64,
    pub conductivity_w_m_k: f64,
    pub density_kg_m3: f64,
    /// Without the heat of fusion.
    pub heat_capacity_j_kg_k: f64,
    pub melting: Option<Melting>,
}

/// The phase-change material of a layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Melting {
    pub onset_c: f64,
    pub end_c: f64,
    /// Per kilogram of the whole foam.
    pub heat_j_kg: f64,
}

/// How the layer is touched.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub start_c: f64,
    pub skin_c: f64,
    pub resistance_m2_k_w: f64,
}

/// The layer after some time of contact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// Heat taken up since the first touch.
    pub heat_j_m2: f64,
    /// Heat that flowed from the skin during the last tenth of the time, on average. The flow at one instant jumps each
    /// time a cell starts to melt.
    pub flow_w_m2: f64,
    /// The side of the layer that faces the skin, averaged over the same time.
    pub surface_c: f64,
    /// Share of transition heat used, including the initial state. For a uniform melting range
    /// this is the melted share. For a scan this is a share of signal, without a phase assignment.
    pub melted: f64,
}

/// An answer with its numerical error.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Answer {
    pub moment: Moment,
    /// Largest expected error of `heat_j_m2` from the size of cells and time steps.
    pub error_j_m2: f64,
    /// The same for `flow_w_m2`.
    pub flow_error_w_m2: f64,
    pub cells: usize,
}

/// Cell updates that one calculation may take.
const MOST_WORK: u64 = 100_000_000;
/// Finer cells are tried until the error is below this share of the heat.
const FINE: f64 = 0.001;
/// Time step in units of (cell size)² over the diffusivity. The cell at the skin needs less than 1/3: heat enters it through
/// half a cell and leaves it through a whole one.
const STEP: f64 = 0.3;
/// Heat is followed to this many diffusion lengths `sqrt(diffusivity · time)`. At this depth a solid has warmed by less
/// than 1e-7 of the difference between skin and foam. Melting only slows the heat down.
const REACH: f64 = 8.0;
/// A layer that has taken up all but this share of its heat counts as warmed through.
const WARM: f64 = 1e-6;
/// Coarse cells may warm through a little too early. The error of such an answer is at least this share of the heat.
const WARM_ERROR: f64 = 1e-4;
/// The heat flow is the mean over this last share of the time.
const LAST: f64 = 0.1;

/// One calculation with one size of cells.
struct Run {
    moment: Moment,
    /// Heat taken up when the last tenth of the time begins.
    before_j_m2: f64,
    /// Heat of fusion that the position of the melting front between two cells can hide.
    front_j_m2: f64,
    /// Cell updates.
    work: u64,
}

/// Caloric law used by one conduction solver. All implementations have the
/// same sensible heat capacity as their layer, and a nondecreasing excess.
trait Heating {
    fn enthalpy(&self, t_c: f64) -> f64;
    fn temperature(&self, h: f64) -> f64;
    fn share(&self, h: f64) -> f64;
    fn transition_j_kg(&self) -> f64;

    // A second narrow peak can reach the surface before it reaches a cell centre.
    fn extra_front(&self, _surface: f64, _first: f64) -> f64 {
        0.0
    }
}

impl Layer {
    fn melting(&self) -> Melting {
        self.melting.unwrap_or(Melting {
            onset_c: 0.0,
            end_c: 0.0,
            heat_j_kg: 0.0,
        })
    }

    /// Heat per kilogram from here to the end of melting, counted from the onset.
    fn full_j_kg(&self) -> f64 {
        let m = self.melting();
        self.heat_capacity_j_kg_k * (m.end_c - m.onset_c) + m.heat_j_kg
    }
}

impl Heating for Layer {
    /// J/kg above the solid at the onset of melting.
    fn enthalpy(&self, t_c: f64) -> f64 {
        let m = self.melting();
        let share = if t_c <= m.onset_c {
            0.0
        } else if t_c >= m.end_c {
            1.0
        } else {
            (t_c - m.onset_c) / (m.end_c - m.onset_c)
        };
        self.heat_capacity_j_kg_k * (t_c - m.onset_c) + share * m.heat_j_kg
    }

    fn temperature(&self, h: f64) -> f64 {
        let (m, full) = (self.melting(), self.full_j_kg());
        let (width, c) = (m.end_c - m.onset_c, self.heat_capacity_j_kg_k);
        if h <= 0.0 {
            m.onset_c + h / c
        } else if h >= full {
            m.end_c + (h - full) / c
        } else {
            m.onset_c + h * width / full
        }
    }

    fn share(&self, h: f64) -> f64 {
        if self.melting().heat_j_kg > 0.0 {
            (h / self.full_j_kg()).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    fn transition_j_kg(&self) -> f64 {
        self.melting().heat_j_kg
    }
}

impl Layer {
    /// The most heat that the layer can take up, when all of it is as warm as the skin.
    #[must_use]
    pub fn most_j_m2(&self, contact: &Contact) -> f64 {
        self.limit(contact, self)
    }

    fn limit(&self, contact: &Contact, law: &impl Heating) -> f64 {
        let per_kg = law.enthalpy(contact.skin_c) - law.enthalpy(contact.start_c);
        self.density_kg_m3 * self.thickness_m * per_kg
    }

    /// The layer after `seconds` of contact, calculated with this many cells. `None` when that takes too many steps.
    #[must_use]
    pub fn touched(&self, contact: &Contact, seconds: f64, cells: usize) -> Option<Moment> {
        self.follow(contact, seconds, cells, self)
            .map(|run| run.moment)
    }

    fn valid(&self, contact: &Contact, seconds: f64) -> bool {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let melting_ok = self.melting.is_none_or(|m| {
            m.onset_c.is_finite()
                && m.end_c.is_finite()
                && m.heat_j_kg.is_finite()
                && m.end_c >= m.onset_c
                && m.heat_j_kg >= 0.0
                && self.full_j_kg().is_finite()
        });
        positive(self.thickness_m)
            && positive(self.conductivity_w_m_k)
            && positive(self.density_kg_m3)
            && positive(self.heat_capacity_j_kg_k)
            && positive(seconds)
            && contact.start_c.is_finite()
            && contact.skin_c.is_finite()
            && contact.skin_c >= contact.start_c
            && contact.resistance_m2_k_w.is_finite()
            && contact.resistance_m2_k_w >= 0.0
            && melting_ok
    }

    fn follow(
        &self,
        contact: &Contact,
        seconds: f64,
        cells: usize,
        law: &impl Heating,
    ) -> Option<Run> {
        if cells == 0 || cells as u64 > MOST_WORK || !self.valid(contact, seconds) {
            return None;
        }
        let c = self.heat_capacity_j_kg_k;
        let temperature = |h: f64| law.temperature(h);
        let diffusivity = self.conductivity_w_m_k / (self.density_kg_m3 * c);
        let depth = self.thickness_m.min(REACH * (diffusivity * seconds).sqrt());
        let size = depth / cells as f64;
        let (mass, inside) = (self.density_kg_m3 * size, self.conductivity_w_m_k / size);
        let at_skin = 1.0 / (contact.resistance_m2_k_w + 0.5 / inside);
        let raw_steps = seconds * inside / (STEP * mass * c);
        let steps = raw_steps.ceil().max(1.0);
        let dt = seconds / steps;
        let start = law.enthalpy(contact.start_c);
        let end = law.enthalpy(contact.skin_c);
        let most = self.limit(contact, law);
        if [diffusivity, depth, size, mass, inside, at_skin, dt]
            .iter()
            .any(|v| !v.is_finite() || *v <= 0.0)
            || !raw_steps.is_finite()
            || !steps.is_finite()
            || !start.is_finite()
            || !end.is_finite()
            || !most.is_finite()
            || most < 0.0
        {
            return None;
        }
        let (mut heat, mut done) = (0.0, 0.0);
        let late = ((1.0 - LAST) * steps).floor();
        let mut before_last = None;
        let mut work = 0;
        let mut h = vec![start; cells];
        while done < steps && heat < most * (1.0 - WARM) {
            work += cells as u64;
            if work > MOST_WORK {
                return None;
            }
            if before_last.is_none() && done >= late {
                before_last = Some((heat, done * dt));
            }
            let mut here = temperature(h[0]);
            let mut into = at_skin * (contact.skin_c - here);
            heat += dt * into;
            for i in 0..cells {
                let next = h.get(i + 1).map_or(here, |h| temperature(*h));
                let out = inside * (here - next);
                h[i] += dt * (into - out) / mass;
                (here, into) = (next, out);
            }
            done += 1.0;
        }
        // A layer that has warmed through before the last tenth takes up no more.
        let flow = before_last.map_or(0.0, |(before, at)| (heat - before) / (seconds - at));
        let surface = |flow: f64| contact.skin_c - flow * contact.resistance_m2_k_w;
        let melted = |h: f64| law.share(h);
        let liquid = h.iter().map(|h| melted(*h)).sum::<f64>();
        let reached = depth / self.thickness_m;
        // The surface has melted this far, but the first cells may still count as solid.
        let now = surface(at_skin * (contact.skin_c - temperature(h[0])));
        let surface_heat = law.enthalpy(now);
        let at_surface = (melted(surface_heat) - melted(start)).max(0.0);
        let front = liquid - cells as f64 * melted(start);
        let hidden = if front > 4.0 * at_surface {
            (at_surface / front).sqrt()
        } else {
            0.5
        };
        let moment = Moment {
            heat_j_m2: heat,
            flow_w_m2: flow,
            surface_c: surface(flow),
            melted: liquid / cells as f64 * reached + melted(start) * (1.0 - reached),
        };
        let before_j_m2 = before_last.map_or(heat, |(before, _)| before);
        let front_j_m2 = (mass * law.transition_j_kg() * at_surface * hidden)
            .max(mass * law.extra_front(surface_heat, h[0]));
        if [
            moment.heat_j_m2,
            moment.flow_w_m2,
            moment.surface_c,
            moment.melted,
            before_j_m2,
            front_j_m2,
            now,
            surface_heat,
        ]
        .iter()
        .any(|v| !v.is_finite())
            || h.iter().any(|v| !v.is_finite())
        {
            return None;
        }
        Some(Run {
            moment,
            before_j_m2,
            front_j_m2,
            work,
        })
    }

    /// The layer after `seconds` of contact, with cells as fine as the answer needs. `None` when that takes too many
    /// steps.
    ///
    /// Halving the cells divides the error by four, or by two at a sharp melting front. The error stated here is twice the
    /// last change, which is enough for both, and at least half of the change before, because three cell sizes agree by
    /// chance less often than two.
    ///
    /// Sizes that all miss a thin melted layer agree as well. So the error also counts the heat of fusion of half a cell
    /// once the surface melts, and less of it once more than four cells have melted.
    ///
    /// The heat flow needs the heat at two times, so both must be known this well.
    #[must_use]
    pub fn after(&self, contact: &Contact, seconds: f64) -> Option<Answer> {
        self.refine(contact, seconds, self)
    }

    fn refine(&self, contact: &Contact, seconds: f64, law: &impl Heating) -> Option<Answer> {
        let most = self.limit(contact, law);
        // The error of a heat that three sizes of cells give as `first`, `second` and `now`.
        let error = |now: f64, second: f64, first: f64, front_j_m2: f64| {
            let change = (2.0 * (now - second).abs()).max((second - first).abs() / 2.0);
            let warm = most - now <= WARM * most;
            change + if warm { WARM_ERROR * most } else { front_j_m2 }
        };
        let mut answer = None;
        let (mut before, mut last): (Option<Run>, Option<Run>) = (None, None);
        for cells in (0..=10).map(|power| 1_usize << power) {
            let Some(run) = self.follow(contact, seconds, cells, law) else {
                break;
            };
            if let (Some(first), Some(second)) = (&before, &last) {
                let [now, heat_2, heat_1] = [&run, second, first].map(|run| run.moment.heat_j_m2);
                let [early, early_2, early_1] = [&run, second, first].map(|run| run.before_j_m2);
                let error_j_m2 = error(now, heat_2, heat_1, run.front_j_m2);
                let error_before = error(early, early_2, early_1, run.front_j_m2);
                let flow_error_w_m2 = (error_j_m2 + error_before) / (LAST * seconds);
                if [error_j_m2, error_before, flow_error_w_m2]
                    .iter()
                    .any(|v| !v.is_finite())
                {
                    return None;
                }
                answer = Some(Answer {
                    moment: run.moment,
                    error_j_m2,
                    flow_error_w_m2,
                    cells,
                });
                if error_j_m2.max(error_before) <= FINE * now {
                    break;
                }
            }
            // Half the cell size takes eight times the work.
            if run.work > MOST_WORK / 8 {
                break;
            }
            (before, last) = (last, Some(run));
        }
        answer
    }
}
