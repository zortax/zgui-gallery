use super::data::{CORES, MEMORY_OTHER, MOUNTS};
use super::live::{Live, push};

impl Live {
    /// The machine as a whole: every CPU, memory, the network and the disks.
    pub(super) fn step_machine(&mut self, t: f64, total: f64, resident: f64) {
        for core in 0..CORES {
            let r = self.random();
            let last = *self.cores[core].back().unwrap_or(&0.0);
            let target =
                (total * (0.55 + 0.9 * r) + 3.0 * (t * 0.3 + core as f64).sin()).clamp(0.5, 100.0);
            push(&mut self.cores[core], 0.5 * last + 0.5 * target);
        }
        let running = total / 100.0 * CORES as f64;
        for (load, keep) in self.load.iter_mut().zip([0.9835, 0.9967, 0.9989]) {
            *load = *load * keep + running * (1.0 - keep);
        }

        let swap = *self.swap.back().unwrap_or(&0.0);
        let r = self.random();
        push(&mut self.memory, MEMORY_OTHER + resident / 1024.0);
        push(&mut self.swap, (swap + 0.002 * (r - 0.48)).clamp(0.3, 1.2));
        self.cache = 3.1 + 0.25 * (t / 40.0).sin();

        // A download every half minute or so; otherwise the trickle of a desktop at work.
        let (r, s) = (self.random(), self.random());
        let downloading = self.tick % 29 < 7;
        let received = if downloading {
            1700.0 + 1500.0 * r
        } else {
            30.0 + 180.0 * r * r
        };
        let sent = if s > 0.93 {
            240.0 + 300.0 * r
        } else {
            12.0 + 40.0 * s
        };
        let (rx, tx) = (
            *self.received.back().unwrap_or(&0.0),
            *self.sent.back().unwrap_or(&0.0),
        );
        push(&mut self.received, 0.45 * rx + 0.55 * received);
        push(&mut self.sent, 0.45 * tx + 0.55 * sent);
        self.received_total += received / 1_048_576.0;
        self.sent_total += sent / 1_048_576.0;

        let (mut read, mut write) = (0.0, 0.0);
        for (i, mount) in MOUNTS.iter().enumerate() {
            let (r, w) = (self.random(), self.random());
            let sample = &mut self.mounts[i];
            sample.read = if r < 0.2 {
                0.0
            } else {
                mount.read * (0.2 + 1.6 * r)
            };
            sample.write = if w < 0.25 {
                0.0
            } else {
                mount.write * (0.2 + 1.6 * w)
            };
            sample.used =
                (sample.used + (sample.write - 0.6 * mount.write) / 1000.0).clamp(0.0, mount.total);
            read += sample.read;
            write += sample.write;
        }
        push(&mut self.disk_read, read);
        push(&mut self.disk_write, write);
    }
}
