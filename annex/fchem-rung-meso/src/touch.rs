//! How much heat one foam layer takes up from skin, and how much of it by melting (fc-bd-001-aibjf).
//!
//! The layer touches skin of constant temperature through a contact resistance. Its back is insulated. Each cell carries
//! the enthalpy `c·T` plus the heat of fusion of the share that has melted. This share rises evenly from the onset to the
//! end of melting, and there is no delay. Heat moves between cells by their temperatures at the start of a time step, so
//! what leaves one cell enters the next, and no heat is lost.
//!
//! The steps are so short that no cell can overshoot its neighbours. The error in time then falls with the square of the
//! cell size, like the error in space, and the difference between cell sizes covers both. In a short time heat reaches only
//! the front of a thick layer, so only this part is divided into cells.
//!
//! Results are Estimated. `docs/delivery/BD-554/slab.py` solves the same equations with implicit steps, and
//! `tests/touch.rs` compares the two.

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
    /// Share of the phase-change material that has melted, with what was liquid at the start. 0 without any.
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

    /// The most heat that the layer can take up, when all of it is as warm as the skin.
    #[must_use]
    pub fn most_j_m2(&self, contact: &Contact) -> f64 {
        let per_kg = self.enthalpy(contact.skin_c) - self.enthalpy(contact.start_c);
        self.density_kg_m3 * self.thickness_m * per_kg
    }

    /// The layer after `seconds` of contact, calculated with this many cells. `None` when that takes too many steps.
    #[must_use]
    pub fn touched(&self, contact: &Contact, seconds: f64, cells: usize) -> Option<Moment> {
        self.follow(contact, seconds, cells).map(|run| run.moment)
    }

    fn follow(&self, contact: &Contact, seconds: f64, cells: usize) -> Option<Run> {
        let (m, full) = (self.melting(), self.full_j_kg());
        let (width, c) = (m.end_c - m.onset_c, self.heat_capacity_j_kg_k);
        let temperature = |h: f64| {
            if h <= 0.0 {
                m.onset_c + h / c
            } else if h >= full {
                m.end_c + (h - full) / c
            } else {
                m.onset_c + h * width / full
            }
        };
        let diffusivity = self.conductivity_w_m_k / (self.density_kg_m3 * c);
        let depth = self.thickness_m.min(REACH * (diffusivity * seconds).sqrt());
        let size = depth / cells as f64;
        let (mass, inside) = (self.density_kg_m3 * size, self.conductivity_w_m_k / size);
        let at_skin = 1.0 / (contact.resistance_m2_k_w + 0.5 / inside);
        let steps = (seconds * inside / (STEP * mass * c)).ceil().max(1.0);
        let dt = seconds / steps;
        let most = self.most_j_m2(contact);
        let (mut heat, mut done) = (0.0, 0.0);
        let late = ((1.0 - LAST) * steps).floor();
        let mut before_last = None;
        let mut work = 0;
        let start = self.enthalpy(contact.start_c);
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
        let melted = |h: f64| {
            if m.heat_j_kg > 0.0 {
                (h / full).clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        let liquid = h.iter().map(|h| melted(*h)).sum::<f64>();
        let reached = depth / self.thickness_m;
        // The surface has melted this far, but the first cells may still count as solid.
        let now = surface(at_skin * (contact.skin_c - temperature(h[0])));
        let at_surface = (melted(self.enthalpy(now)) - melted(start)).max(0.0);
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
        Some(Run {
            moment,
            before_j_m2: before_last.map_or(heat, |(before, _)| before),
            front_j_m2: mass * m.heat_j_kg * at_surface * hidden,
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
        let most = self.most_j_m2(contact);
        // The error of a heat that three sizes of cells give as `first`, `second` and `now`.
        let error = |now: f64, second: f64, first: f64, front_j_m2: f64| {
            let change = (2.0 * (now - second).abs()).max((second - first).abs() / 2.0);
            let warm = most - now <= WARM * most;
            change + if warm { WARM_ERROR * most } else { front_j_m2 }
        };
        let mut answer = None;
        let (mut before, mut last): (Option<Run>, Option<Run>) = (None, None);
        for cells in (0..=10).map(|power| 1_usize << power) {
            let Some(run) = self.follow(contact, seconds, cells) else {
                break;
            };
            if let (Some(first), Some(second)) = (&before, &last) {
                let [now, heat_2, heat_1] = [&run, second, first].map(|run| run.moment.heat_j_m2);
                let [early, early_2, early_1] = [&run, second, first].map(|run| run.before_j_m2);
                let error_j_m2 = error(now, heat_2, heat_1, run.front_j_m2);
                let error_before = error(early, early_2, early_1, run.front_j_m2);
                answer = Some(Answer {
                    moment: run.moment,
                    error_j_m2,
                    flow_error_w_m2: (error_j_m2 + error_before) / (LAST * seconds),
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
