//! A patch: every setting of the synth as one plain value, which is what a preset holds and
//! what the browser compares to tell whether the sound was changed since it was loaded.

use super::data::Preset;
use super::kinds::{Dest, FilterType, LfoShape, Source, Wave};
use super::param::{COUNT, OscKnob, Param, Stage};

/// One row of the modulation matrix. The id keys the row, so it keeps its place while the
/// rows around it come and go.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct Route {
    pub id: u32,
    pub source: Source,
    pub dest: Dest,
    /// From −100 % to +100 %.
    pub amount: f64,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Patch {
    pub values: [f64; COUNT],
    pub waves: [Wave; 2],
    pub osc_on: [bool; 2],
    pub filter: FilterType,
    pub lfo: LfoShape,
    pub sync: bool,
    pub fx_on: [bool; 3],
    /// The matrix without the rows' ids, which mean nothing outside the window.
    pub routes: Vec<(Source, Dest, f64)>,
}

impl Patch {
    /// Every parameter at its default.
    pub fn init() -> Self {
        let mut values = [0.0; COUNT];
        for param in all_params() {
            values[param.index()] = param.spec().default;
        }
        Self {
            values,
            waves: [Wave::Saw, Wave::Square],
            osc_on: [true, true],
            filter: FilterType::LowPass,
            lfo: LfoShape::Sine,
            sync: false,
            fx_on: [false, false, true],
            routes: Vec::new(),
        }
    }

    pub fn from_preset(preset: &Preset) -> Self {
        let mut patch = Self::init();
        for (env, values) in [preset.amp, preset.fenv].into_iter().enumerate() {
            for (stage, value) in Stage::ALL.into_iter().zip(values) {
                patch.values[Param::Env(env, stage).index()] = value;
            }
        }
        for &(param, value) in preset.set {
            patch.values[param.index()] = value;
        }
        patch.waves = preset.waves;
        patch.osc_on = [
            true,
            patch.values[Param::Osc(1, OscKnob::Level).index()] > 0.0,
        ];
        patch.filter = preset.filter;
        patch.lfo = preset.lfo;
        patch.sync = preset.sync;
        patch.fx_on = preset.fx;
        patch.routes = preset.routes.to_vec();
        patch
    }

    pub fn value(&self, param: Param) -> f64 {
        self.values[param.index()]
    }
}

/// Every parameter, in index order.
pub fn all_params() -> impl Iterator<Item = Param> {
    let osc = (0..2).flat_map(|osc| OscKnob::ALL.map(move |knob| Param::Osc(osc, knob)));
    let filter = [
        Param::Cutoff,
        Param::Resonance,
        Param::Drive,
        Param::FilterEnv,
    ];
    let envs = (0..2).flat_map(|env| Stage::ALL.map(move |stage| Param::Env(env, stage)));
    let fx = (0..3).flat_map(|fx| [Param::Fx(fx, 0), Param::Fx(fx, 1)]);
    osc.chain(filter)
        .chain(envs)
        .chain([Param::LfoRate, Param::LfoAmount])
        .chain(fx)
        .chain([Param::Master])
}
