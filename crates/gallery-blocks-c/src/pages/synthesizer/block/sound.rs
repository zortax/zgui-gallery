use zgui::prelude::*;

use super::data::ROUTES;
use super::kinds::{Dest, FilterType, LfoShape, Source, Wave};
use super::param::{COUNT, Param, Taper};
use super::patch::{Patch, Route};

/// The patch being played, as signals: one per knob and one per choice, so each control and
/// each drawing wakes only for what it reads. Its methods are the only code that changes a
/// sound.
#[derive(Copy, Clone)]
pub struct Sound {
    pub values: [RwSignal<f64, LocalStorage>; COUNT],
    pub waves: [RwSignal<Wave, LocalStorage>; 2],
    pub osc_on: [RwSignal<bool, LocalStorage>; 2],
    pub filter: RwSignal<FilterType, LocalStorage>,
    pub lfo: RwSignal<LfoShape, LocalStorage>,
    pub sync: RwSignal<bool, LocalStorage>,
    pub fx_on: [RwSignal<bool, LocalStorage>; 3],
    pub routes: RwSignal<Vec<Route>, LocalStorage>,
    next_id: StoredValue<u32, LocalStorage>,
}

impl Sound {
    pub fn new(patch: &Patch) -> Self {
        let sound = Self {
            values: std::array::from_fn(|at| RwSignal::new_local(patch.values[at])),
            waves: patch.waves.map(RwSignal::new_local),
            osc_on: patch.osc_on.map(RwSignal::new_local),
            filter: RwSignal::new_local(patch.filter),
            lfo: RwSignal::new_local(patch.lfo),
            sync: RwSignal::new_local(patch.sync),
            fx_on: patch.fx_on.map(RwSignal::new_local),
            routes: RwSignal::new_local(Vec::new()),
            next_id: StoredValue::new_local(1),
        };
        sound.routes.set(sound.number(&patch.routes));
        sound
    }

    pub fn get(self, param: Param) -> f64 {
        self.values[param.index()].get()
    }

    pub fn get_untracked(self, param: Param) -> f64 {
        self.values[param.index()].get_untracked()
    }

    /// Sets a parameter, kept inside its range and, for stepped ones, on a whole number.
    pub fn set(self, param: Param, value: f64) {
        let spec = param.spec();
        let mut value = value.clamp(spec.min, spec.max);
        if spec.taper == Taper::Steps {
            value = value.round();
        }
        let signal = self.values[param.index()];
        if signal.get_untracked() != value {
            signal.set(value);
        }
    }

    /// Moves a parameter by a number of steps along its knob's travel.
    pub fn nudge(self, param: Param, steps: f64) {
        let at = param.fraction(self.get_untracked(param)) + steps * param.step();
        self.set(param, param.value_at(at));
    }

    pub fn reset(self, param: Param) {
        self.set(param, param.spec().default);
    }

    /// Replaces every setting with a patch's.
    pub fn load(self, patch: &Patch) {
        for (signal, value) in self.values.iter().zip(patch.values) {
            if signal.get_untracked() != value {
                signal.set(value);
            }
        }
        for osc in 0..2 {
            self.waves[osc].set(patch.waves[osc]);
            self.osc_on[osc].set(patch.osc_on[osc]);
        }
        self.filter.set(patch.filter);
        self.lfo.set(patch.lfo);
        self.sync.set(patch.sync);
        for fx in 0..3 {
            self.fx_on[fx].set(patch.fx_on[fx]);
        }
        self.routes.set(self.number(&patch.routes));
    }

    /// The settings as a patch. Read inside a reactive closure, it tracks every one of them.
    pub fn capture(self) -> Patch {
        Patch {
            values: self.values.map(|signal| signal.get()),
            waves: self.waves.map(|signal| signal.get()),
            osc_on: self.osc_on.map(|signal| signal.get()),
            filter: self.filter.get(),
            lfo: self.lfo.get(),
            sync: self.sync.get(),
            fx_on: self.fx_on.map(|signal| signal.get()),
            routes: self.routes.with(|routes| {
                routes
                    .iter()
                    .map(|r| (r.source, r.dest, r.amount))
                    .collect()
            }),
        }
    }

    // ---- Modulation matrix ---------------------------------------------------------------

    /// Adds a row with the first destination no row uses yet, while there is room.
    pub fn add_route(self) {
        let routes = self.routes.get_untracked();
        if routes.len() >= ROUTES {
            return;
        }
        let dest = Dest::ALL
            .iter()
            .copied()
            .find(|dest| routes.iter().all(|r| r.dest != *dest))
            .unwrap_or(Dest::Cutoff);
        let route = self.number(&[(Source::Lfo, dest, 25.0)]);
        self.routes.update(|routes| routes.extend(route));
    }

    pub fn remove_route(self, id: u32) {
        self.routes.update(|routes| routes.retain(|r| r.id != id));
    }

    pub fn edit_route(self, id: u32, edit: impl FnOnce(&mut Route)) {
        self.routes.update(|routes| {
            if let Some(route) = routes.iter_mut().find(|r| r.id == id) {
                edit(route);
            }
        });
    }

    /// Gives each row of a patch's matrix an id of its own.
    fn number(self, routes: &[(Source, Dest, f64)]) -> Vec<Route> {
        routes
            .iter()
            .map(|&(source, dest, amount)| {
                let id = self.next_id.get_value();
                self.next_id.set_value(id + 1);
                Route {
                    id,
                    source,
                    dest,
                    amount,
                }
            })
            .collect()
    }
}
