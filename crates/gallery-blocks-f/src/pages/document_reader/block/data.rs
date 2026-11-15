//! The paper the reader opens: a twelve-page systems preprint, typeset in two columns.

use super::model::{Builder, Doc, Figure, Table};

pub const FILE_NAME: &str = "tidewater-preprint.pdf";
pub const RUNNING_TITLE: &str = "Tidewater: Forecasting Eviction Pressure";
pub const RUNNING_AUTHORS: &str = "Ortega, Lind, Achebe and Tanabe";

const TRACES: Table = Table {
    head: &[
        "Trace",
        "Service",
        "Requests",
        "Objects",
        "Footprint",
        "Mean size",
        "Bursts / day",
    ],
    rows: &[
        &[
            "A",
            "Photo sharing",
            "2.41 B",
            "318 M",
            "41.6 TB",
            "131 KB",
            "14.2",
        ],
        &[
            "B",
            "Package mirror",
            "0.87 B",
            "22 M",
            "9.8 TB",
            "446 KB",
            "6.5",
        ],
        &[
            "C",
            "Video thumbnails",
            "3.92 B",
            "701 M",
            "27.3 TB",
            "39 KB",
            "21.8",
        ],
        &[
            "D",
            "Feature store",
            "1.66 B",
            "145 M",
            "12.1 TB",
            "83 KB",
            "9.1",
        ],
    ],
    align: "llrrrrr",
};

const ACCURACY: Table = Table {
    head: &["Horizon", "A", "B", "C", "D"],
    rows: &[
        &["30 s", "6.1", "5.4", "7.9", "6.6"],
        &["60 s", "8.7", "7.2", "10.8", "9.0"],
        &["90 s", "11.9", "9.6", "14.1", "12.2"],
        &["120 s", "15.8", "12.3", "18.6", "16.0"],
    ],
    align: "lrrrr",
};

const SETTINGS: Table = Table {
    head: &["Setting", "Value"],
    rows: &[
        &["Sampling interval", "1 s"],
        &["History per signal", "60 samples"],
        &["Features", "15 and an intercept"],
        &["Horizons", "30, 60, 90, 120 s"],
        &["Quantiles", "0.5, 0.9, 0.99"],
        &["Training window", "4 h"],
        &["Retraining", "every 10 min"],
        &["Steps per retraining", "60"],
        &["Step size", "0.05, × 0.9 per step"],
        &["Score histogram", "64 buckets"],
    ],
    align: "ll",
};

const MECHANISMS: Table = Table {
    head: &["Trace", "Gate only", "Flusher only", "Both", "Interaction"],
    rows: &[
        &["A", "19", "11", "32", "+2"],
        &["B", "16", "9", "27", "+2"],
        &["C", "21", "11", "34", "+2"],
        &["D", "18", "10", "30", "+2"],
    ],
    align: "lrrrr",
};

const RESULTS: Table = Table {
    head: &[
        "Trace",
        "Hit % (all)",
        "Hit % (TW)",
        "Writes (all)",
        "Writes (TW)",
        "Δ writes",
        "p99 (all)",
        "p99 (TW)",
    ],
    rows: &[
        &["A", "87.3", "87.0", "3.42", "2.31", "−32%", "14.8", "8.9"],
        &["B", "92.1", "91.9", "1.18", "0.86", "−27%", "9.6", "6.4"],
        &["C", "81.6", "81.3", "4.87", "3.20", "−34%", "19.2", "11.5"],
        &["D", "89.4", "89.1", "2.05", "1.44", "−30%", "11.3", "6.9"],
    ],
    align: "lrrrrrrr",
};

/// Builds the document.
pub fn paper() -> Doc {
    let mut b = Builder::default();

    // ---- page 1 ---------------------------------------------------------------------------
    b.page();
    b.full();
    b.title(
        "Tidewater: Forecasting Eviction Pressure in Tiered Object Caches",
        "Inés Ortega¹   Mikkel Lind¹   Chidi Achebe²   Yuki Tanabe¹",
        &[
            "¹ Department of Computer Science, Vellmar University",
            "² Northgate Systems Laboratory",
        ],
        "Preprint · March 2026 · Under review",
    );
    b.abstract_(
        "Tiered object caches put a large flash tier behind a small DRAM tier so that one server \
         can hold terabytes of hot objects. Flash, however, punishes bursts: when admissions surge, \
         the log-structured tier evicts whole segments at once, write amplification climbs and \
         read latency suffers precisely when demand is highest. Today's admission policies react \
         to that pressure only after it has built up. We present Tidewater, a controller that \
         forecasts eviction pressure 30 to 120 seconds ahead from three inexpensive signals — the \
         admission rate, the fill velocity of open segments and the drift of reuse distances — \
         and acts before the surge arrives, throttling low-value admissions and flushing ahead of \
         it. Its forecaster is an online quantile regressor of 9 KB that retrains every ten \
         minutes on the server it runs on. Across four production traces, Tidewater cuts flash \
         writes by 31% on average and the 99th-percentile read latency during bursts by 38%, \
         while keeping the hit ratio within 0.4 points of admitting everything.",
    );
    b.keywords("caching · flash storage · admission control · time-series forecasting");
    b.columns();
    b.h1("1", "Introduction");
    b.first(
        "A modern object cache rarely fits in memory. Photo services, package mirrors and feature \
         stores serve working sets of tens of terabytes, and the economical way to hold them close \
         to clients is a tiered cache: a few hundred gigabytes of DRAM in front of several \
         terabytes of NVMe flash [3, 16]. The DRAM tier absorbs the hottest objects; the flash \
         tier catches the long tail that would otherwise travel back to the origin store.",
    );
    b.p(
        "Flash is cheap per byte but has a narrow appetite for writes. Drives are rated for a \
         fixed number of full-device writes per day, and a cache that writes too much wears its \
         drives out in months rather than years [7].¹ Most flash caches therefore organise the \
         tier as a log of large segments and evict a whole segment at a time, which keeps \
         device-level write amplification low in the steady state [3, 15].",
    );
    b.p(
        "The price of this design is paid at eviction. A segment leaves the cache whole, and \
         every object in it that is still being read must either be copied forward into an open \
         segment, which is another write, or be lost, which is another miss.",
    );
    b.footnote(
        "1",
        "A 3.84 TB drive rated for one drive write per day tolerates about 7 PB over five years; \
         at the peak rates of Section 2.2 a cache would use that up in 14 months.",
    );
    b.next_column();
    b.p(
        "The steady state, unfortunately, is not where caches spend their worst minutes. When an \
         album goes viral or a popular package publishes a release, thousands of objects that \
         have never been seen enter the cache within seconds. Every one of them is admitted to \
         flash on its way out of DRAM, open segments fill faster than the cleaner can reclaim \
         closed ones, and the tier starts evicting segments that still hold objects the next \
         request will want. We call the rate at which this happens the eviction pressure of the \
         tier, and Section 2 shows that it, rather than the average write rate, decides both the \
         wear of the drives and the tail latency clients see.",
    );
    b.p(
        "Bursts are not rare. In the four production traces we study, pressure crosses 1% of \
         capacity per minute between six and twenty-two times a day, and every crossing lasts \
         long enough to fill several segments. Most are caused by ordinary events, such as a \
         release, a scheduled batch job or a popular upload, rather than by attacks or failures.",
    );
    b.p(
        "Existing admission policies treat pressure as something to measure. A probabilistic \
         filter admits a fixed fraction of candidates [7]; a reactive throttle tightens once the \
         write rate has crossed a threshold. Both act late: by the time the write rate is high,",
    );

    // ---- page 2 ---------------------------------------------------------------------------
    b.page();
    b.columns();
    b.first(
        "the segments are already full and the objects that matter have already been displaced. \
         This paper asks whether the cache can see a burst coming, and argues that it can. \
         Pressure is not random: it follows the admission rate with a lag of tens of seconds, \
         because a new object spends that long in DRAM before it is demoted, and it is preceded \
         by a recognisable drift in the reuse distances of recent requests.",
    );
    b.p(
        "We present Tidewater, a controller that forecasts eviction pressure and acts on the \
         forecast. It samples three signals once a second, predicts the upper quantiles of \
         pressure over the next two minutes with a model small enough to retrain on the cache \
         server itself, and drives two actuators: an admission gate that sheds the candidates \
         least likely to be read again, and a flusher that seals and writes partially filled \
         segments early, while the device still has bandwidth to spare.",
    );
    b.p("Our contributions are:");
    b.items(&[
        "• A characterisation of eviction pressure across four production traces, showing that \
         bursts account for 9% of the time but 41% of flash writes (§2).",
        "• Tidewater, a forecaster and controller that acts up to two minutes ahead of a burst at \
         a cost of 0.3% of one core (§3, §4).",
        "• An evaluation that replays a week of each trace against four admission policies on \
         real drives, and an analysis of the bursts it misses (§5).",
    ]);
    b.h1("2", "Background and motivation");
    b.h2("2.1", "Tiered object caches");
    b.first(
        "Figure 1 shows the cache we study. Requests are served from a DRAM tier of 256 GB, \
         managed with segmented LRU. Objects evicted from DRAM are candidates for the flash tier, \
         and an admission policy decides which of them are written. Admitted objects are \
         appended to one of a few open segments² of 256 MB; a full segment is sealed and written \
         sequentially. When the tier is full, the oldest segment is evicted whole, and any object \
         in it that is still being read is lost unless it is copied forward.",
    );
    b.p(
        "This design is close to that of most deployed flash caches [3, 15, 18]. Its virtue is \
         that the device sees only large sequential writes, so the drive's own write \
         amplification stays near one. Its weakness is that the cache's write amplification —",
    );
    b.footnote(
        "2",
        "We use “segment” in the log-structured sense of Rosenblum and Ousterhout [14].",
    );
    b.next_column();
    b.first(
        "the bytes written to flash for every byte of object admitted — depends entirely on how \
         much live data the evicted segments still hold. In the steady state that fraction is \
         small, because segments are evicted in the order they were filled and the objects in \
         the oldest ones have mostly gone cold.",
    );
    b.h2("2.2", "Bursts and eviction pressure");
    b.first(
        "During a burst the order breaks down. Segments fill in seconds rather than minutes, the \
         tier evicts segments that were sealed only recently, and the objects in them have had no \
         time to go cold. To keep the hit ratio, the cache copies them forward into the open \
         segments, which fills those faster still. We define the eviction pressure P(t) as the \
         fraction of the tier's capacity that is evicted per minute; in our traces it sits below \
         0.4% for most of the day and rises past 2% during bursts.",
    );
    b.p(
        "Bursts are short but expensive. Across the four traces of Table 1, the minutes in which \
         pressure exceeds 1% make up 9% of the week and 41% of all bytes written to flash. They \
         are also when clients wait: the device is busy with copy-forward writes, reads queue \
         behind them, and the 99th-percentile read latency during bursts is 2.6 times that of \
         calm periods. A policy that only lowers the average write rate leaves this untouched.",
    );
    b.p(
        "Two observations make bursts predictable. First, pressure lags admissions: an object \
         demoted from DRAM was admitted to DRAM, on average, 38 seconds earlier, so a surge of \
         new keys shows up in DRAM long before it reaches flash. Second, a burst of new content \
         lengthens the reuse distances of the requests around it, a drift that can be measured \
         cheaply with spatial sampling [19]. Together they give a lead of 30 to 120 seconds, \
         which is ample time for a controller to act.",
    );

    b.p(
        "Neither observation is new on its own. Admission spikes are visible in the traffic of \
         every large cache [16, 24], and reuse distances are the basis of miss-ratio curves \
         [19]. What has not been done is to use them together, as a forecast of the next minute, \
         to decide what the flash tier should accept.",
    );
    b.p(
        "The rest of this paper describes how Tidewater does so. Section 3 presents its design, \
         Section 4 its implementation and Section 5 an evaluation on the traces of Table 1; \
         Section 6 discusses its limits and Section 7 related work.",
    );
    // ---- page 3 ---------------------------------------------------------------------------
    b.page();
    b.full();
    b.figure(
        Figure::Overview,
        "Figure 1.",
        "The cache and Tidewater's place in it. Objects demoted from DRAM pass through the \
         admission gate into open flash segments; the forecaster reads three signals each second \
         and sets the gate's threshold and the flusher's schedule.",
    );
    b.columns();
    b.h1("3", "Design");
    b.first(
        "Tidewater has three parts: a sampler that turns the cache's own counters into three \
         signals, a forecaster that predicts the distribution of pressure over the next two \
         minutes, and a controller that turns the forecast into a gate threshold and a flush \
         schedule. None of them sits on the request path. The sampler reads counters the cache \
         already keeps, and the controller changes two numbers that the admission path reads \
         without a lock.",
    );
    b.p(
        "Figure 1 shows where each part sits. The three run on one background thread, share no \
         state with the request path other than two numbers, and can be switched off at run \
         time, in which case the cache behaves exactly as Admit-all.",
    );
    b.h2("3.1", "Signals");
    b.first(
        "We considered fourteen candidate signals and kept the three that carried most of the \
         predictive power in an ablation on Trace A. Each is computed over a sliding window of \
         ten seconds and sampled once a second.",
    );
    b.p(
        "The admission rate a(t) is the number of bytes per second demoted from DRAM and \
         offered to the gate, whether or not they are admitted. It is the most direct leading \
         indicator: what is demoted now will be written soon.",
    );
    b.p(
        "Its weakness is that it says nothing about which objects are demoted. A surge of \
         demotions of objects that are already on flash costs no writes at all, because the gate \
         finds them there and drops the duplicate. The sampler therefore counts only candidates \
         whose key is not in the flash index, a lookup the admission path performs anyway.",
    );
    b.next_column();
    b.p(
        "The fill velocity v(t) is the rate at which the open segments fill, as a fraction of a \
         segment per second. Unlike the admission rate, it reflects the gate's current \
         decisions and the copy-forward traffic, so it tells the forecaster how much of the \
         offered load is actually reaching the device.",
    );
    b.p("The reuse drift d(t) is the change in the median reuse distance of sampled requests \
         between the last ten seconds and the ten before. A burst of new content makes requests \
         to old content rarer, which stretches their reuse distances before the new content has \
         been demoted from DRAM at all. We sample one request in a hundred by the hash of its key, as SHARDS does, which costs one hash per request.");
    b.p(
        "All three are normalised by their median over the previous hour, so the model learns \
         shapes rather than magnitudes and carries over between servers of different sizes.",
    );
    b.h2("3.2", "Forecasting pressure");
    b.first(
        "The forecaster predicts quantiles of the pressure P(t + h) for horizons h of 30, 60, 90 \
         and 120 seconds. We predict quantiles rather than the mean because the controller cares \
         about the upper tail: a forecast that is right on average but misses the start of a \
         burst is of no use.",
    );

    b.p(
        "Classical time-series models were our first attempt. An ARIMA model fitted to the \
         pressure series alone [27] predicted the daily swell well and the bursts not at all, \
         because nothing in the series itself announces a burst; the signals that do are the \
         three above.",
    );
    // ---- page 4 ---------------------------------------------------------------------------
    b.page();
    b.columns();
    b.first(
        "For each horizon h and quantile τ the model is linear in a feature vector x(t) built \
         from the last sixty samples of each signal: the latest value, the means over 10, 30 and \
         60 seconds, and the slope of a least-squares line through the last 30 seconds. With the \
         three signals that makes fifteen features and an intercept.",
    );
    b.equation("Q̂τ(t + h)  =  wτ,h · x(t)", "(1)");
    b.p(
        "The weights are fitted by minimising the pinball loss over the most recent four hours of \
         samples [8], for τ in {0.5, 0.9, 0.99}. With four horizons and three quantiles the model \
         holds twelve weight vectors of sixteen single-precision numbers: 768 bytes of weights, \
         and with the sample history 9 KB in all.",
    );
    b.equation("Lτ(y, ŷ)  =  max( τ(y − ŷ), (τ − 1)(y − ŷ) )", "(2)");
    b.p(
        "We retrain every ten minutes with sixty steps of stochastic subgradient descent, \
         starting from the previous weights, which takes 4 ms on one core. A simpler model was a \
         deliberate choice. A gradient-boosted forest trained offline was 9% more accurate at \
         the 60-second horizon, but it needed a separate training pipeline, did not adapt to a \
         server whose workload changed, and its errors were hard to explain to operators.",
    );
    b.p(
        "Retraining on the server has a second benefit: the model follows the workload. When \
         Trace B's mirror began serving a new language release halfway through the week, the \
         weights of the reuse-drift features roughly doubled within an hour, and the error of \
         the forecast returned to its usual level without any intervention.",
    );
    b.h2("3.3", "Acting on the forecast");
    b.first(
        "The controller turns the 0.9 quantile of the forecast into two decisions. The gate \
         admits a candidate only if its estimated value exceeds a threshold θ(t); the flusher \
         seals open segments early when a burst is predicted, so that the burst begins with \
         empty segments and an idle device. Both decisions are recomputed once a second, after the forecast.",
    );
    b.p(
        "The gate scores each candidate by the number of DRAM hits it received divided by its \
         size, a cheap proxy for hit density [4]. In calm periods θ is zero and every candidate \
         is admitted. When the forecast for the next 60 seconds exceeds a target pressure P*, θ \
         rises so that the expected admitted bytes match what the tier can absorb at P*:",
    );
    b.next_column();
    b.equation("θ(t)  =  F⁻¹( 1 − P* / Q̂0.9(t + 60) )", "(3)");
    b.p(
        "where F is the empirical distribution of candidate scores over the last minute, kept in \
         a 64-bucket histogram. The threshold falls back to zero when the forecast drops below P* \
         for thirty seconds, so the gate does not stay closed after a burst has passed.",
    );
    b.p(
        "The flusher looks further ahead. When the 120-second forecast crosses P*, it seals the \
         open segments once they are 60% full instead of waiting for them to fill, and it pauses \
         copy-forward for objects with a single hit. Both cost a little capacity in calm \
         periods; both pay for it many times over when the burst arrives to an idle device.",
    );
    b.p(
        "We set P* to 1% of capacity per minute for all traces, the level above which the \
         drives' read latency starts to rise in our measurements (§5.5). Operators who value \
         drive life over hit ratio can lower it.",
    );
    b.p(
        "The controller is deliberately simple. We tried a proportional-integral controller on \
         the measured pressure and a model-predictive one that optimised the threshold over the \
         whole horizon; neither did measurably better than equation (3) on any trace, and both \
         were harder to tune.",
    );
    b.h1("4", "Implementation");
    b.first(
        "We implemented Tidewater in Ebb, a tiered object cache written in Rust for this work, \
         which follows the segment design of Section 2.1. The sampler, forecaster and controller \
         are 2,300 lines; the hooks in the cache are another 180. The forecaster runs on a \
         background thread that wakes once a second, so its cost appears in no request's \
         latency. Across all experiments it used 0.3% of one core and 41 KB of memory.",
    );
    b.p(
        "The gate threshold and the flush mark are two atomics that the admission path reads with \
         relaxed ordering.³ A stale value for one admission is harmless; what matters is that the \
         request path never waits for the controller.",
    );
    b.p(
        "Ebb itself is not the subject of this paper. It reproduces the segment layout, \
         admission path and eviction policy of Section 2.1, and under Admit-all its hit ratio \
         and write rate match those of the production caches the traces came from to within 2%.",
    );
    b.footnote(
        "3",
        "Each atomic is read on its own, and no admission needs the two values to agree, so no \
         stronger ordering is required.",
    );

    // ---- page 5 ---------------------------------------------------------------------------
    b.page();
    b.columns();
    b.figure(
        Figure::Pressure,
        "Figure 2.",
        "Eviction pressure on Trace A from 06:00 to 12:00, and Tidewater's 0.9-quantile forecast \
         made 60 seconds earlier. The dashed line is the target P* = 1%.",
    );
    b.p(
        "Ebb exposes the three signals and the forecast as metrics, which made it possible to \
         plot Figure 2 from a live server. The forecast leads the observed pressure by close to \
         the full horizon at the start of each burst and overshoots slightly at its end, which is \
         the behaviour a 0.9 quantile should have.",
    );
    b.p(
        "Two details turned out to matter. First, the histogram of candidate scores must be \
         decayed rather than reset each minute; with a reset, the threshold jumps at minute \
         boundaries and the gate oscillates. Second, the flusher must not seal a segment while \
         a copy-forward into it is in flight, which our first version did and which cost a week \
         of debugging.",
    );
    b.p(
        "The sampler needed care as well. Counting candidates under a lock on the admission path \
         cost 3% of throughput in our first version; the final one keeps per-thread counters \
         that the background thread sums once a second, so the request path pays for one relaxed \
         increment.",
    );
    b.p(
        "Finally, the controller logs every change of the threshold and every early seal with \
         the forecast that caused it. Operators asked for this before anything else: a cache \
         that turns objects away must be able to say why, and the log made the false alarms of \
         Section 5.2 easy to find and explain.",
    );
    b.p(
        "Ebb, the controller and the trace replayer will be released under an open-source \
         licence with the final version of this paper.",
    );
    b.next_column();
    b.h1("5", "Evaluation");
    b.first(
        "We ask four questions. How accurate is the forecast (§5.2)? How much flash writing does \
         Tidewater save, and at what cost in hit ratio (§5.3)? What happens to read latency \
         during bursts (§5.4)? And how sensitive are the results to the horizon and the sampling \
         interval (§5.5)?",
    );
    b.h2("5.1", "Setup");
    b.first(
        "We replay a week of each of the four traces in Table 1 against one server with 256 GB of \
         DRAM and a 4 TB NVMe drive, at the timestamps recorded in the trace. Objects are \
         synthetic payloads of the recorded sizes. Each experiment starts with a warm cache, \
         filled by replaying the preceding day.",
    );
    b.p(
        "We compare four admission policies. Admit-all writes every candidate. Probabilistic \
         admits each candidate with probability 0.3, a common setting in deployed caches [7]. \
         Reactive throttle uses Tidewater's gate but sets θ from the measured pressure of the \
         last ten seconds instead of a forecast. Tidewater is the full system.",
    );
    b.p(
        "The traces cover four services with different object sizes and burst rates. Trace A \
         comes from a photo-sharing service, B from a mirror of a language package registry, C \
         from a video-thumbnail service, and D from a feature store for a recommendation model. \
         All were anonymised before we received them; keys are hashed and sizes rounded to the \
         nearest kilobyte.",
    );

    b.p(
        "All experiments run on a server with two 32-core processors, 512 GB of DRAM of which \
         the cache uses 256 GB, and one 4 TB NVMe drive rated for one drive write per day. The \
         replayer runs on a second, identical server and sends requests over a 100 Gb/s link, so \
         the cache server's cores serve only the cache.",
    );
    b.p(
        "We report flash writes as the bytes the cache writes to the drive, copy-forward \
         included, and read latency as measured at the cache server. Each configuration is \
         replayed three times; runs differed by less than 1% in writes and 4% in the \
         99th-percentile latency, and we report the median run.",
    );
    b.p(
        "A week holds several hundred bursts of each trace, as Table 1 shows, and each trace's \
         weekly rhythm: Trace D's feature store is rebuilt every night, and Trace B's mirror is \
         busiest on Tuesdays, when most packages publish.",
    );
    // ---- page 6 ---------------------------------------------------------------------------
    b.page();
    b.full();
    b.table(
        "Table 1.",
        "The four traces. Each covers seven days. A burst is a run of at least one minute in \
         which pressure under Admit-all exceeds 1% of capacity per minute.",
        &TRACES,
    );
    b.columns();
    b.h2("5.2", "Forecast accuracy");
    b.first(
        "Table 2 gives the mean absolute percentage error of the 0.5 quantile at each horizon, \
         measured over minutes in which pressure exceeds 0.5%, where accuracy matters. Error \
         grows with the horizon, from 5–8% at 30 seconds to 12–19% at two minutes, and is \
         highest for Trace C, whose bursts are the shortest.",
    );
    b.table(
        "Table 2.",
        "Mean absolute percentage error of the median forecast, by horizon.",
        &ACCURACY,
    );
    b.p(
        "Accuracy at the median understates what the controller gets. The controller acts on the \
         0.9 quantile, and what it needs is to see a burst coming. Of the 1,042 bursts in the \
         four traces, the 60-second forecast crossed P* before the burst began for 93%, with a \
         median lead of 47 seconds; it raised a false alarm, crossing P* with no burst following \
         within two minutes, 61 times in the week.",
    );
    b.p(
        "Lead time matters as much as recall. A forecast that crosses P* only seconds before a \
         burst is of little use to the flusher, which needs time to seal and write the open \
         segments. Figure 6 in Appendix B shows the distribution of lead times: three quarters \
         of the bursts caught were forecast at least 30 seconds ahead, and a quarter more than a \
         minute ahead.",
    );
    b.p(
        "False alarms cost little. When the gate closes and no burst follows, it turns \
         candidates away for 41 seconds on average before the forecast falls below P* again, and \
         the 61 false alarms of the week cost 0.02 points of hit ratio together.",
    );
    b.next_column();
    b.p(
        "The misses are instructive. Most of the 7% of bursts Tidewater failed to anticipate \
         were caused by a single very large object, such as a package archive of several \
         gigabytes, rather than by many new objects. Such a burst shows in none of the three \
         signals until it is already being written. A size-aware gate, which Section 6 \
         discusses, would handle these better than any forecast.",
    );
    b.p(
        "We also checked that the model transfers. Weights trained on one server of Trace A and \
         frozen performed within 1.2 points of MAPE of weights retrained in place on another \
         server of the same service. Weights trained on Trace A and used on Trace C were 4.8 \
         points worse, which is why Tidewater retrains on the server it runs on.",
    );
    b.h2("5.3", "Flash writes and hit ratio");
    b.first(
        "Figure 3 shows the bytes written to flash under each policy, normalised to Admit-all. \
         Tidewater writes 27–34% less than Admit-all and 13–21% less than the reactive throttle, \
         which shares its gate and differs only in when it acts. Probabilistic admission writes \
         about as little as Tidewater, but it pays for it at all times, not only during bursts.",
    );

    b.p(
        "The reactive throttle is the more instructive comparison. It uses the same gate and the \
         same threshold rule, and acts on the pressure of the last ten seconds instead of a \
         forecast. Its savings come almost entirely from the second half of each burst, after \
         the open segments have filled; Tidewater's come mostly from the first half, when the \
         flusher has emptied them in advance.",
    );
    b.p(
        "Splitting Tidewater's savings by mechanism makes the same point. On Trace A the gate \
         alone, acting on the forecast, saves 19% of writes and the flusher alone 11%; together \
         they save 32%, slightly more than the sum, because a burst that begins with empty \
         segments needs less copy-forward later (Table 5).",
    );
    // ---- page 7 ---------------------------------------------------------------------------
    b.page();
    b.columns();
    b.figure(
        Figure::Writes,
        "Figure 3.",
        "Bytes written to flash per day, normalised to Admit-all, for each trace and policy.",
    );
    b.p(
        "The hit ratios in Table 3 show the price. Probabilistic admission loses 1.9 to 3.4 \
         points of hit ratio, because it turns away objects that would have been read again at \
         the same rate in calm periods as in bursts. Tidewater loses 0.2 to 0.3 points. It turns \
         objects away only during bursts and only those with the lowest scores, and many of \
         those would have been evicted unread anyway.",
    );
    b.p(
        "Writes saved in bursts are worth more than writes saved on average. Because Tidewater \
         flattens the peaks, the drive's busiest minute of the week under Tidewater wrote 58% \
         fewer bytes than under Admit-all. Peak write bandwidth, not total bytes, is what sizes \
         the device in a deployment that must meet a latency target, so the saving can also be \
         taken as a smaller or cheaper drive.",
    );
    b.p(
        "Fewer writes also mean longer-lived drives. At the write rates of Table 3, a 4 TB drive \
         rated for one drive write per day lasts 3.2 years under Admit-all on Trace C and 4.9 \
         years under Tidewater; on the other three traces both outlast the five-year warranty, \
         Tidewater by a wider margin.",
    );
    b.p(
        "The gap in hit ratio between Tidewater and the probabilistic filter is widest on Trace \
         C, whose small objects are requested again often. There, probabilistic admission turns \
         away 70% of the thumbnails that are read again within the hour; Tidewater turns away \
         6%, all of them during bursts.",
    );
    b.p(
        "We also ran Admit-all with a drive twice as large. It writes as many bytes as on the \
         smaller drive, since the admitted bytes are the same, and its hit ratio rises by 1.1 \
         points. A larger drive buys hit ratio; it does nothing for bursts.",
    );
    b.next_column();
    b.h2("5.4", "Read latency during bursts");
    b.first(
        "Figure 4 shows the distribution of read latency⁴ on Trace C during bursts. Admit-all has a \
         long tail: the 99th percentile is 19.2 ms, against 4.1 ms in calm periods, because \
         reads queue behind copy-forward writes. The reactive throttle shortens the tail only a \
         little, as it closes the gate after the queue has formed. Tidewater's 99th percentile \
         is 11.5 ms. The flusher has emptied the open segments before the burst begins, and the \
         gate keeps the device below its saturation point throughout.",
    );
    b.figure(
        Figure::Latency,
        "Figure 4.",
        "Read latency during bursts on Trace C, as a cumulative distribution. The x-axis is \
         logarithmic.",
    );
    b.p(
        "Across all four traces, Tidewater lowers the 99th-percentile read latency during bursts \
         by 33–40%, 38% on average. In calm periods it changes nothing measurable: the gate is \
         open, the flusher idle, and latency matches Admit-all to within 0.1 ms at every \
         percentile.",
    );
    b.p(
        "The improvement is largest where bursts are densest. Trace C has the most bursts per \
         day and the smallest objects, so its copy-forward traffic is heaviest; Trace B, with \
         few and long bursts of large objects, gains least, because the drive spends much of \
         each burst writing the new objects themselves, which no controller can avoid.",
    );
    b.p(
        "The median read latency during bursts improves less, from 1.6 to 1.2 ms on Trace C: \
         most reads are served from DRAM and never wait for the drive. Tail latency at the \
         client, which includes the network, improves by 24% on average, because the network \
         adds its own tail.",
    );
    b.footnote(
        "4",
        "Latency is measured at the cache server, from the arrival of a request to the last byte \
         of its response, and excludes the network.",
    );

    // ---- page 8 ---------------------------------------------------------------------------
    b.page();
    b.full();
    b.table(
        "Table 3.",
        "Results for each trace under Admit-all (all) and Tidewater (TW): hit ratio in percent, \
         flash writes in terabytes per day, and 99th-percentile read latency during bursts in \
         milliseconds.",
        &RESULTS,
    );
    b.columns();
    b.h2("5.5", "Sensitivity");
    b.first(
        "Figure 5 varies the two settings an operator is most likely to touch: the horizon the \
         gate acts on and the sampling interval. The write saving is flat between horizons of 60 \
         and 120 seconds, falls off at 30 seconds, where the gate reacts too late to help, and \
         again at 180 seconds, where the forecast is too uncertain and the gate closes on false \
         alarms. Sampling every second or every two seconds makes no difference; at ten seconds \
         the reuse drift becomes too noisy to be useful.",
    );
    b.figure(
        Figure::Sensitivity,
        "Figure 5.",
        "Reduction in flash writes on Trace A, in percent, by the horizon of the forecast the \
         gate acts on and the sampling interval.",
    );
    b.p(
        "The two failures have different causes. Short horizons fail because the flusher needs \
         time: with a horizon of 30 seconds the burst begins before the open segments have been \
         sealed and written. Long horizons fail because the 0.9 quantile widens with the horizon \
         until it crosses P* on the swell of an ordinary afternoon.",
    );
    b.p(
        "The best horizon depends weakly on the size of the tier. On a 2 TB drive, which fills \
         twice as fast, the gate does best on the 30-second forecast; on an 8 TB drive, on the \
         90-second one. The defaults of 60 seconds for the gate and 120 for the flusher were \
         within one point of the best on every size we tried, and every result in this paper \
         uses them.",
    );
    b.next_column();
    b.p(
        "The target pressure P* trades writes against hit ratio. Halving it to 0.5% saves a \
         further 6 points of writes on Trace A at a cost of 0.7 points of hit ratio; doubling it \
         to 2% gives back 9 points of writes and recovers 0.1 points. We found 1% a sensible \
         default for every trace, which matches the knee in the drives' latency curve.",
    );
    b.p(
        "Finally, we removed one signal at a time. Without the admission rate, the forecast \
         missed 31% of bursts; without the fill velocity, 12%; without the reuse drift, 14%, and \
         the median lead fell from 47 to 22 seconds. The drift is the cheapest of the three to \
         compute wrongly and the most valuable to get right: it is the only signal that moves \
         before any new object has left DRAM.",
    );
    b.h1("6", "Discussion");
    b.first(
        "Tidewater forecasts a quantity that the cache controls in part. When the gate closes, \
         pressure falls, and the model is retrained on data shaped by its own actions. We have \
         not seen this cause instability, which we attribute to the gate acting on the forecast \
         of admitted and rejected bytes alike: the admission rate is measured before the gate. A \
         system that fed back only admitted bytes would need more care.",
    );
    b.p(
        "Bursts caused by one very large object, discussed in Section 5.2, would be better \
         served by a size-aware rule that streams such objects to flash in their own segment, \
         bypassing the open segments entirely. The two mechanisms are complementary, and we \
         plan to combine them.",
    );

    b.p(
        "The feedback also changes what the model sees. Bursts that the gate tames look smaller \
         in the pressure series than they would have been, which could teach the model that \
         bursts are mild. Inputs measured before the gate still show each burst at full size; \
         freezing the weights for a week moved the forecast by less than 2%.",
    );
    // ---- page 9 ---------------------------------------------------------------------------
    b.page();
    b.columns();
    b.p(
        "Our traces come from four services in two organisations. Services with no daily rhythm, \
         or with bursts much shorter than the time an object spends in DRAM, give the forecaster \
         less to work with. For those, a reactive throttle captures most of the benefit, and \
         Tidewater degrades to it gracefully: with no lead, the forecast follows the measurement.",
    );
    b.p(
        "Finally, the target P* is a single number for the whole tier. A cache that serves \
         tenants with different service levels might want a target per tenant, and the gate's \
         score could then weigh a candidate by its tenant's priority. Nothing in the forecaster \
         would need to change.",
    );
    b.h1("7", "Related work");
    b.first(
        "Flash caches. Flashield filters admissions with a classifier that predicts whether an \
         object will be read again before it is evicted [7]. Kangaroo combines a log with a \
         set-associative cache to hold billions of tiny objects [15], and CacheLib describes the \
         engineering of a production hybrid cache [3]. These systems decide what to admit; \
         Tidewater decides when admission must become selective, and could use any of their \
         scores in its gate. CloudCache sizes flash caches on demand from reuse working sets [22], \
         and Cheng et al. study what an offline-optimal flash cache would write [23].",
    );
    b.p(
        "Eviction policies. A long line of work improves the choice of what to evict, from LRU-K \
         [13], 2Q [10] and ARC [11] to hit-density policies [4], hyperbolic caching [5], learned \
         policies [17] and simple FIFO queues [20]. These policies optimise the hit ratio under \
         a given admission stream. Our concern is the rate of that stream, and the policies \
         compose with Tidewater rather than compete with it.",
    );
    b.p(
        "Cache modelling. Miss-ratio curves summarise how a cache's hit ratio depends on its size, \
         and SHARDS makes them cheap to build online by spatial sampling [19]. We borrow its \
         sampling for the reuse drift. Cliffhanger uses shadow queues to find and avoid \
         performance cliffs [6]; Tidewater avoids a cliff in time rather than in size.",
    );
    b.p(
        "Talus removes performance cliffs by partitioning a cache so that each part sits on the \
         convex hull of the miss curve [26]. Tidewater's gate plays a related role over time, \
         keeping the tier off the steep part of its write curve during bursts. Studies of large \
         key-value caches [18, 24, 25] document the bursts it exploits.",
    );
    b.next_column();
    b.p("Forecasting for systems. Quantile regression [8] and its online variants are standard \
         tools for forecasting resource demand, and the methods in Hyndman and Athanasopoulos \
         [9] cover the classical alternatives we compared against, among them ARIMA [27]. Work on tail latency [12] \
         motivates acting on upper quantiles rather than means.");
    b.p(
        "Log-structured storage. The segment design of flash caches descends from log-structured \
         file systems [14], whose cleaning cost under bursty writes has been studied extensively \
         [2]. Tidewater's early flushing resembles proactive cleaning, but is driven by a \
         forecast of the incoming load rather than by the state of the log.",
    );
    b.p(
        "I/O schedulers such as mClock reserve device bandwidth for classes of requests [28]. \
         Tidewater could hand its forecast to such a scheduler, which would then reserve \
         bandwidth for reads during a burst instead of only lowering the write load.",
    );
    b.h1("8", "Conclusion");
    b.first(
        "Bursts of new content are rare, short and responsible for a large share of a flash \
         cache's writes and of its clients' worst latencies. They are also predictable a minute \
         or more ahead from signals every cache already has. Tidewater turns that prediction \
         into two simple actions, a selective gate and an early flush, and cuts flash writes by \
         31% and burst tail latency by 38% at almost no cost in hit ratio. We think caches \
         should treat eviction pressure as something to forecast rather than measure, and hope \
         Tidewater makes that easy.",
    );
    b.p(
        "More broadly, many systems react to load they could have predicted: autoscalers, \
         compaction schedulers and garbage collectors among them. The signals that predict their \
         bursts are often counted already, as they were here, and a small model trained where \
         the system runs may be all it takes to use them.",
    );
    b.h2("", "Acknowledgements");
    b.first(
        "We thank the operators of the four services for their traces and their patience, Petra \
         Holm for the drives, and the anonymous reviewers for comments that improved this paper. This work was supported in part by a grant from the Vellmar Research Council.",
    );

    // ---- page 10 --------------------------------------------------------------------------
    b.page();
    b.columns();
    b.references(
        true,
        1,
        &[
            "L. A. Belady. A study of replacement algorithms for a virtual-storage computer. IBM \
             Systems Journal, 5(2):78–101, 1966.",
            "P. Desnoyers. Analytic modeling of SSD write performance. In Proc. SYSTOR, 2012.",
            "B. Berg, D. S. Berger, S. McAllister, I. Grosof, S. Gunasekar, J. Lu, M. Uhlar, J. \
             Carrig, N. Beckmann, M. Harchol-Balter and G. R. Ganger. The CacheLib caching engine: \
             design and experiences at scale. In Proc. OSDI, 2020.",
            "N. Beckmann, H. Chen and A. Cidon. LHD: improving cache hit rate by maximizing hit \
             density. In Proc. NSDI, 2018.",
            "A. Blankstein, S. Sen and M. J. Freedman. Hyperbolic caching: flexible caching for \
             web applications. In Proc. USENIX ATC, 2017.",
            "A. Cidon, A. Eisenman, M. Alizadeh and S. Katti. Cliffhanger: scaling performance \
             cliffs in web memory caches. In Proc. NSDI, 2016.",
            "A. Eisenman, A. Cidon, E. Pergament, O. Haimovich, R. Stutsman, M. Alizadeh and S. \
             Katti. Flashield: a hybrid key-value cache that controls flash write amplification. \
             In Proc. NSDI, 2019.",
            "R. Koenker and G. Bassett. Regression quantiles. Econometrica, 46(1):33–50, 1978.",
            "R. J. Hyndman and G. Athanasopoulos. Forecasting: Principles and Practice. OTexts, \
             2nd edition, 2018.",
            "T. Johnson and D. Shasha. 2Q: a low overhead high performance buffer management \
             replacement algorithm. In Proc. VLDB, 1994.",
            "N. Megiddo and D. S. Modha. ARC: a self-tuning, low overhead replacement cache. In \
             Proc. FAST, 2003.",
            "J. Dean and L. A. Barroso. The tail at scale. Communications of the ACM, \
             56(2):74–80, 2013.",
            "E. J. O'Neil, P. E. O'Neil and G. Weikum. The LRU-K page replacement algorithm for \
             database disk buffering. In Proc. SIGMOD, 1993.",
            "M. Rosenblum and J. K. Ousterhout. The design and implementation of a log-structured \
             file system. ACM Transactions on Computer Systems, 10(1):26–52, 1992.",
        ],
    );
    b.next_column();
    b.references(
        false,
        15,
        &[
            "S. McAllister, B. Berg, J. Tutuncu-Macias, J. Yang, S. Gunasekar, J. Lu, D. S. \
             Berger, N. Beckmann and G. R. Ganger. Kangaroo: caching billions of tiny objects on \
             flash. In Proc. SOSP, 2021.",
            "Q. Huang, K. Birman, R. van Renesse, W. Lloyd, S. Kumar and H. C. Li. An analysis of \
             Facebook photo caching. In Proc. SOSP, 2013.",
            "Z. Song, D. S. Berger, K. Li and W. Lloyd. Learning relaxed Belady for content \
             distribution network caching. In Proc. NSDI, 2020.",
            "J. Yang, Y. Yue and K. V. Rashmi. A large-scale analysis of hundreds of in-memory \
             key-value cache clusters at Twitter. ACM Transactions on Storage, 17(3), 2021.",
            "C. A. Waldspurger, N. Park, A. Garthwaite and I. Ahmad. Efficient MRC construction \
             with SHARDS. In Proc. FAST, 2015.",
            "J. Yang, Y. Zhang, Z. Qiu, Y. Yue and K. V. Rashmi. FIFO queues are all you need for \
             cache eviction. In Proc. SOSP, 2023.",
            "G. Einziger, R. Friedman and B. Manes. TinyLFU: a highly efficient cache admission \
             policy. ACM Transactions on Storage, 13(4), 2017.",
            "D. Arteaga, J. Cabrera, J. Xu, S. Sundararaman and M. Zhao. CloudCache: on-demand \
             flash cache management for cloud computing. In Proc. FAST, 2016.",
            "Y. Cheng, F. Douglis, P. Shilane, G. Wallace, P. Desnoyers and K. Li. Erasing \
             Belady's limitations: in search of flash cache offline optimality. In Proc. USENIX \
             ATC, 2016.",
            "B. Atikoglu, Y. Xu, E. Frachtenberg, S. Jiang and M. Paleczny. Workload analysis of a \
             large-scale key-value store. In Proc. SIGMETRICS, 2012.",
            "R. Nishtala, H. Fugal, S. Grimm, M. Kwiatkowski, H. Lee, H. C. Li, R. McElroy, M. \
             Paleczny, D. Peek, P. Saab, D. Stafford, T. Tung and V. Venkataramani. Scaling \
             Memcache at Facebook. In Proc. NSDI, 2013.",
            "N. Beckmann and D. Sanchez. Talus: a simple way to remove cliffs in cache \
             performance. In Proc. HPCA, 2015.",
            "G. E. P. Box, G. M. Jenkins, G. C. Reinsel and G. M. Ljung. Time Series Analysis: \
             Forecasting and Control. Wiley, 5th edition, 2015.",
            "A. Gulati, A. Merchant and P. J. Varman. mClock: handling throughput variability for \
             hypervisor IO scheduling. In Proc. OSDI, 2010.",
        ],
    );

    // ---- page 11 --------------------------------------------------------------------------
    b.page();
    b.columns();
    b.h1("A", "Forecaster details");
    b.first(
        "Table 4 lists the forecaster's settings. They were chosen on Trace A, in a week that the \
         evaluation does not use, and kept unchanged for every trace and every experiment.",
    );
    b.table("Table 4.", "The forecaster's settings.", &SETTINGS);
    b.p(
        "The step size decays within each retraining but starts afresh at the next, so the model \
         can still move when the workload does. Weights are clipped to [−8, 8] after each step, \
         which never binds in steady operation but keeps one corrupt sample from throwing the \
         forecast off for ten minutes.",
    );
    b.p(
        "Quantile crossing, where the 0.9 forecast falls below the 0.5 one, happens in about one \
         sample in five thousand. We sort the three quantiles after each prediction, the standard \
         remedy, which costs nothing.",
    );
    b.p(
        "The features are computed incrementally. Each signal keeps a ring of its last sixty \
         samples together with running sums for the three means and the slope, so a new sample \
         costs a constant number of additions, and a prediction twelve dot products of sixteen \
         numbers.",
    );
    b.p(
        "The forecaster's memory is dominated by the sample history, which holds four hours of \
         the three signals and their features; the weights themselves are 768 bytes. Keeping \
         the history in half-precision numbers would halve it with no measurable change in \
         accuracy, which we have not needed to do.",
    );
    b.p(
        "When a server starts, it has no history to train on. It then uses the weights another \
         server of the same service published at its last retraining, which Section 5.2 shows \
         transfer well within a service, and replaces them with its own after four hours.",
    );
    b.next_column();
    b.h1("B", "Additional results");
    b.first(
        "Figure 6 shows how far ahead of each burst the 60-second forecast first crossed P*, for \
         the bursts it caught. A lead longer than the horizon is possible, because the 0.9 \
         quantile rises before the median does.",
    );
    b.figure(
        Figure::Lead,
        "Figure 6.",
        "Lead time of the forecast for the bursts it caught, as a cumulative distribution per \
         trace.",
    );
    b.p(
        "Trace B's bursts are forecast earliest, with a median lead of 71 seconds: a package \
         release is preceded by a minute or more of downloads by other mirrors and by build \
         systems, which shows in the reuse drift. Trace C's are forecast latest, with a median of \
         33 seconds, because a thumbnail is demoted from DRAM soon after it is first requested.",
    );
    b.p(
        "Traces A and D lie between, with medians of 47 and 52 seconds. Their bursts are of two \
         kinds, viral content and scheduled jobs, and the scheduled ones are forecast earlier, \
         because the daily swell they ride on is itself in the features.",
    );
    b.p(
        "We also measured how the forecast degrades when one signal is delayed, as it would be on \
         a server whose counters are read less often than once a second. A delay of five \
         seconds in the reuse drift shortens the median lead by four seconds on every trace and \
         changes recall by less than a point; a delay of thirty seconds costs 9 points of recall \
         on Trace C and 3 on the others.",
    );
    b.p(
        "Finally, the forecast errs on the side of caution. Of the minutes in which it predicted \
         pressure above P* and none came, most followed a burst that ended sooner than its \
         shape suggested; the forecaster had learned that bursts tend to come in pairs, which on \
         Traces A and D they often do.",
    );

    // ---- page 12 --------------------------------------------------------------------------
    b.page();
    b.full();
    b.table(
        "Table 5.",
        "Flash writes saved by each of Tidewater's mechanisms on its own and by both together, in \
         percent of Admit-all.",
        &MECHANISMS,
    );
    b.columns();
    b.h1("C", "Reproducing the results");
    b.first(
        "Every figure and table in this paper is produced by one script from the logs of the \
         replays. A replay takes a trace, a policy and a configuration file, warms the cache with \
         the day before the trace, and writes a log of every flash write, every eviction and \
         every read slower than a millisecond, together with the controller's own log.",
    );
    b.p(
        "Replaying one trace for a week under one policy takes between nine and twenty hours on \
         the hardware of Section 5.1, most of it spent waiting for the drive: the replayer issues \
         requests at their recorded times. A faster mode that ignores the timestamps preserves \
         hit ratios and write volumes but not latency, and we used it only for the sensitivity \
         study of Figure 5.",
    );
    b.p(
        "The drive is secure-erased and preconditioned with two full sequential writes before \
         each replay, so that every replay starts from the same internal state. Without this, the \
         99th-percentile latency of a replay depended on the one before it by up to 15%.",
    );
    b.next_column();
    b.h1("D", "Trace anonymisation");
    b.first(
        "The services that provided the traces hashed every key with a keyed hash before the \
         traces left their premises, rounded object sizes to the nearest kilobyte, and removed \
         client addresses. Timestamps are kept to the millisecond, since bursts are a property of \
         time, and the traces were shifted so that each starts on a Monday at midnight.",
    );
    b.p(
        "Rounding sizes changes the bytes written by less than 0.1%. Hashing keys hides which \
         objects are popular but not how often each is requested, which is all a cache, and \
         Tidewater, can see.",
    );

    b.finish()
}
