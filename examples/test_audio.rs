use rodio::source::{SineWave, Source};
use rodio::{OutputStream, Sink};
use std::time::Duration;
use std::thread;

fn main() {
    println!("Testing audio output...");
    let (_stream, handle) = OutputStream::try_default().expect("Failed to get output stream");

    // Test 1: blocking
    println!("Test 1: Blocking 440Hz for 500ms...");
    let sink = Sink::try_new(&handle).unwrap();
    sink.append(SineWave::new(440.0).take_duration(Duration::from_millis(500)).amplify(0.5));
    sink.sleep_until_end();
    println!("  Done.");

    // Test 2: detach (like the game uses)
    println!("Test 2: Detached 880Hz for 500ms...");
    let sink = Sink::try_new(&handle).unwrap();
    sink.append(SineWave::new(880.0).take_duration(Duration::from_millis(500)).amplify(0.5));
    sink.detach();
    thread::sleep(Duration::from_millis(600));
    println!("  Done.");

    // Test 3: rapid fire detach (simulating game shoot)
    println!("Test 3: Rapid detach (3 quick tones)...");
    for freq in [440.0, 660.0, 880.0] {
        let sink = Sink::try_new(&handle).unwrap();
        sink.append(SineWave::new(freq).take_duration(Duration::from_millis(150)).amplify(0.5));
        sink.detach();
        thread::sleep(Duration::from_millis(200));
    }
    println!("  Done.");

    // Keep stream alive a bit longer
    thread::sleep(Duration::from_millis(500));
    println!("All tests complete.");
}
