use zgui::time::{Duration, Instant};

use zgui::prelude::*;
use zgui::{component, view};
use zgui_ui::prelude::*;

/// What one finished count found.
#[derive(Clone, Copy, PartialEq)]
struct Answer {
    below: usize,
    primes: usize,
    took: Duration,
}

#[component]
pub fn AsyncPrimes() -> impl IntoView {
    install_stylesheet("example-reactivity-async", include_str!("async_work.css"));
    let answer = RwSignal::new(None::<Answer>);
    let busy = RwSignal::new(false);
    // Which request is current. A result that arrives for an older one is discarded.
    let current = StoredValue::new(0_u64);

    let count = move |below: usize| {
        let ticket = current.get_value() + 1;
        current.set_value(ticket);
        busy.set(true);
        // A UI task: it may touch signals. It waits for the worker without blocking a frame.
        spawn(async move {
            let started = Instant::now();
            // Plain data moves to a worker thread; the result comes back to the UI thread.
            let primes = blocking(move || count_primes(below)).await;
            if current.get_value() == ticket {
                answer.set(Some(Answer {
                    below,
                    primes,
                    took: started.elapsed(),
                }));
                busy.set(false);
            }
        });
    };

    view! {
        column(class = "primes") {
            row(class = "doc-row") {
                Button(variant = ButtonVariant::Outline, on:click = move |_| count(1_000_000)) {
                    "Below 1 million"
                }
                Button(variant = ButtonVariant::Outline, on:click = move |_| count(10_000_000)) {
                    "10 million"
                }
                Button(variant = ButtonVariant::Outline, on:click = move |_| count(60_000_000)) {
                    "60 million"
                }
            }
            row(class = "primes__result") {
                if move || busy.get() {
                    Spinner(label = "Counting")
                    text {"Counting on a worker thread. The interface keeps drawing."}
                } else {
                    text {
                        {move || match answer.get() {
                            Some(found) => format!(
                                "{} primes below {} · {} ms on a worker",
                                grouped(found.primes),
                                grouped(found.below),
                                found.took.as_millis()
                            ),
                            None => "Pick a limit to count the primes below it.".to_owned(),
                        }}
                    }
                }
            }
        }
    }
}

/// The sieve of Eratosthenes: plain, CPU-bound work that has no business on the UI thread.
fn count_primes(below: usize) -> usize {
    if below < 3 {
        return 0;
    }
    let mut composite = vec![false; below];
    let mut count = 0;
    for n in 2..below {
        if !composite[n] {
            count += 1;
            let mut multiple = n * n;
            while multiple < below {
                composite[multiple] = true;
                multiple += n;
            }
        }
    }
    count
}

/// `1234567` as `1,234,567`.
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
