use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

// Link to the C function
extern "C" {
    fn countDownToZero(n: i64) -> i64;
}

const TARGET_DURATION_MS: i64 = 10000;
const DELTA_MS: i64 = 100;

fn count_down_to_zero_in_millis(n: i64) -> i64 {
    let start_time = Instant::now();
    unsafe {
        countDownToZero(n);
    }
    start_time.elapsed().as_millis() as i64
}

fn calibrate_main_loop(target_ms: i64, delta_ms: i64) -> (i64, i64) {
    let mut current_counter: i64 = 2;
    let mut current_duration_ms: i64;
    let mut iterations = 0;

    loop {
        current_duration_ms = count_down_to_zero_in_millis(current_counter);

        if current_duration_ms < 100 {
            current_counter *= 2;
        } else {
            iterations += 1;
            println!("  {} {}", current_counter, current_duration_ms);

            if (target_ms - current_duration_ms).abs() <= delta_ms {
                break;
            }

            let next_counter = (current_counter as f64 * target_ms as f64 / current_duration_ms as f64) as i64;
            current_counter = next_counter;

            if iterations == 10 {
                return (0, 0);
            }
        }
    }
    (current_counter, current_duration_ms)
}

fn cpu_bench(target_ms: i64, delta_ms: i64) {
    let num_procs = num_cpus::get();
    println!("num_threads = {}", num_procs);

    let (countdown_value, duration_ms) = calibrate_main_loop(target_ms, delta_ms);

    if countdown_value != 0 {
        println!("counter = {}", countdown_value);
        println!("duration_ms = {}", duration_ms);

        // Atomic flag to synchronize thread start
        let threads_waiting = Arc::new(AtomicU8::new(1));
        let mut handles = Vec::with_capacity(num_procs);

        for _ in 0..num_procs {
            let waiting = Arc::clone(&threads_waiting);
            let handle = thread::spawn(move || {
                // Spin/Sleep until main thread flips the switch
                while waiting.load(Ordering::Relaxed) == 1 {
                    thread::sleep(Duration::from_millis(1));
                }
                count_down_to_zero_in_millis(countdown_value)
            });
            handles.push(handle);
        }

        // Give threads time to spawn
        thread::sleep(Duration::from_millis(3000));

        // Signal all threads to start the work
        threads_waiting.store(0, Ordering::SeqCst);

        let mut tsum: i64 = 0;
        for handle in handles {
            if let Ok(time) = handle.join() {
                tsum += time;
            }
        }

        let tsum2 = (duration_ms * num_procs as i64) as f64;
        let dop = (tsum2 / tsum as f64) * num_procs as f64;

        println!("dop = {:.1}", dop);
        println!("num_cores = {} ({})", (dop + 0.499) as i32, num_procs);
    } else {
        println!("\nUnstable computer environment detected, exiting.");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut target_ms = TARGET_DURATION_MS;
    let mut delta_ms = DELTA_MS;

    if args.len() == 3 {
        target_ms = args[1].parse().unwrap_or(TARGET_DURATION_MS);
        delta_ms = args[2].parse().unwrap_or(DELTA_MS);
    }

    // Only 1 iteration as per original code's logic
    cpu_bench(target_ms, delta_ms);
}