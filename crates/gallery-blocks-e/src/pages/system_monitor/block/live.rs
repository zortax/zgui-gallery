use std::collections::VecDeque;
use std::f64::consts::TAU;

use super::data::{CORES, HISTORY, MOUNTS, PROCESSES, UPTIME};

/// What one process is doing right now.
#[derive(Copy, Clone, Debug)]
pub struct Sample {
    /// Share of all CPUs, in percent.
    pub cpu: f64,
    /// Resident memory, in MiB.
    pub memory: f64,
    pub threads: u32,
    /// CPU time used since it started, in seconds of one CPU.
    pub cpu_time: f64,
}

/// What one file system is doing right now.
#[derive(Copy, Clone, Debug)]
pub struct MountSample {
    /// In GB.
    pub used: f64,
    /// In MB/s.
    pub read: f64,
    pub write: f64,
}

/// One reading of the whole machine, with the last minute of history for every graph.
/// Histories hold [`HISTORY`] values, oldest first.
#[derive(Clone)]
pub struct Live {
    /// How many readings have been taken.
    pub tick: u64,
    pub uptime: u64,
    pub load: [f64; 3],
    pub processes: Vec<Sample>,
    pub process_cpu: Vec<VecDeque<f64>>,
    pub cores: Vec<VecDeque<f64>>,
    /// Memory and swap in use, in GiB.
    pub memory: VecDeque<f64>,
    pub swap: VecDeque<f64>,
    pub cache: f64,
    /// Network rates, in KiB/s, and totals since boot, in GiB.
    pub received: VecDeque<f64>,
    pub sent: VecDeque<f64>,
    pub received_total: f64,
    pub sent_total: f64,
    pub mounts: Vec<MountSample>,
    /// Every disk's reads and writes together, in MB/s.
    pub disk_read: VecDeque<f64>,
    pub disk_write: VecDeque<f64>,
    seed: u64,
}

fn history(value: f64) -> VecDeque<f64> {
    std::iter::repeat_n(value, HISTORY).collect()
}

/// Adds the newest value and drops the oldest.
pub(super) fn push(history: &mut VecDeque<f64>, value: f64) {
    history.pop_front();
    history.push_back(value);
}

impl Live {
    /// The first reading, with a minute of history already behind it.
    pub fn new() -> Self {
        let mut live = Self {
            tick: 0,
            uptime: UPTIME - HISTORY as u64,
            load: [1.84, 1.62, 1.40],
            processes: PROCESSES
                .iter()
                .map(|p| Sample {
                    cpu: p.cpu,
                    memory: p.memory,
                    threads: p.threads,
                    cpu_time: p.cpu * 2_400.0 + f64::from(p.pid % 97) * 3.1,
                })
                .collect(),
            process_cpu: PROCESSES.iter().map(|p| history(p.cpu)).collect(),
            cores: vec![history(20.0); CORES],
            memory: history(9.0),
            swap: history(0.48),
            cache: 3.1,
            received: history(80.0),
            sent: history(20.0),
            received_total: 3.82,
            sent_total: 0.41,
            mounts: MOUNTS
                .iter()
                .map(|m| MountSample {
                    used: m.used,
                    read: m.read,
                    write: m.write,
                })
                .collect(),
            disk_read: history(10.0),
            disk_write: history(20.0),
            seed: 0x5eed_cafe,
        };
        for _ in 0..HISTORY {
            live.step(&[], &[]);
        }
        live.tick = 0;
        live
    }

    /// A small linear congruential generator: deterministic, and enough for a simulation.
    pub(super) fn random(&mut self) -> f64 {
        self.seed = self
            .seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.seed >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// One second passes. Stopped and ended processes use no CPU.
    pub fn step(&mut self, stopped: &[u32], ended: &[u32]) {
        self.tick += 1;
        self.uptime += 1;
        let t = self.tick as f64;
        let mut total = 0.0;
        let mut resident = 0.0;
        for (i, process) in PROCESSES.iter().enumerate() {
            let (r, spike, grow) = (self.random(), self.random(), self.random());
            let sample = &mut self.processes[i];
            if ended.contains(&process.pid) {
                *sample = Sample {
                    cpu: 0.0,
                    memory: 0.0,
                    threads: 0,
                    cpu_time: sample.cpu_time,
                };
                push(&mut self.process_cpu[i], 0.0);
                continue;
            }
            // Each process breathes at its own pace, with noise and the odd spike on top.
            let period = 9.0 + (i * 7 % 23) as f64;
            let wave = (t * TAU / period + i as f64).sin();
            let mut target = process.cpu * (1.0 + process.swing * (0.7 * wave + 1.4 * (r - 0.5)));
            if spike < 0.03 * process.swing {
                target += 2.0 + process.cpu * 3.0;
            }
            sample.cpu = if stopped.contains(&process.pid) {
                0.0
            } else {
                (0.7 * sample.cpu + 0.3 * target.max(0.0)).min(40.0)
            };
            sample.memory = (sample.memory * (1.0 + 0.004 * (grow - 0.46)))
                .clamp(process.memory * 0.8, process.memory * 1.6);
            if grow > 1.0 - 0.03 * process.swing {
                sample.threads = (sample.threads + 1).min(process.threads + 3);
            } else if grow < 0.03 * process.swing {
                sample.threads = sample
                    .threads
                    .saturating_sub(1)
                    .max(process.threads.max(3) - 2);
            }
            sample.cpu_time += sample.cpu / 100.0 * CORES as f64;
            total += sample.cpu;
            resident += sample.memory;
            push(&mut self.process_cpu[i], sample.cpu);
        }
        self.step_machine(t, total, resident);
    }

    /// The share of all CPUs in use, in percent.
    pub fn cpu_total(&self) -> f64 {
        self.cores.iter().filter_map(|c| c.back()).sum::<f64>() / CORES as f64
    }

    /// The newest value of a history.
    pub fn now(history: &VecDeque<f64>) -> f64 {
        history.back().copied().unwrap_or_default()
    }
}
