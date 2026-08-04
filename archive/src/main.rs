mod camera;
mod gesture;
mod input;
mod ml;
mod output;
mod orchestrator;
mod protocol;

use camera::{Scenario, get_landmarks_for_frame, CameraProvider, PlaybackProvider};
use clap::Parser;
use gesture::{PoseClassifier, GestureStateMachine, GestureEvent};
use input::logging::LoggingInput;
use orchestrator::Orchestrator;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "enki")]
#[command(about = "Hand gesture input pipeline")]
struct Args {
    /// Run a scenario (idle, point, pinch, drag, click, jitter)
    #[arg(long)]
    scenario: Option<String>,

    /// Run default demo (mock camera, 30 frames)
    #[arg(long)]
    demo: bool,

    /// Play back a landmark recording from JSON
    #[arg(long)]
    playback: Option<PathBuf>,

    /// Record a scenario to JSON file
    #[arg(long)]
    record: Option<String>,

    /// Output path for recording (used with --record)
    #[arg(long, default_value = "recordings/gesture.json")]
    output: PathBuf,
}

fn main() {
    env_logger::init();
    log::info!("ENKI — hand gesture input pipeline");

    let args = Args::parse();

    if let Some(scenario_name) = &args.scenario {
        run_scenario(scenario_name);
    } else if let Some(path) = &args.playback {
        run_playback(path);
    } else if let Some(scenario_name) = &args.record {
        record_scenario(scenario_name, &args.output);
    } else {
        // Default: run demo
        run_demo();
    }
}

fn run_scenario(scenario_name: &str) {
    let scenario = match Scenario::from_name(scenario_name) {
        Some(s) => s,
        None => {
            log::error!("unknown scenario: {}", scenario_name);
            log::info!("available: idle, point, pinch, drag, click, jitter");
            return;
        }
    };

    let total = scenario.total_frames();
    log::info!("scenario: {} ({} frames)", scenario_name, total);

    let mut sm = GestureStateMachine::new();

    for frame in 0..total {
        let lm = get_landmarks_for_frame(&scenario, frame);
        let pose = PoseClassifier::classify(&lm);
        let event = sm.update(pose);

        match event {
            GestureEvent::None => {}
            GestureEvent::Started(p) => log::info!("Frame {:3}: Started({:?})", frame, p),
            GestureEvent::Held(p) => {
                // Only log first few held events to avoid spam
                if sm.event_count() <= 5 || frame % 30 == 0 {
                    log::debug!("Frame {:3}: Held({:?})", frame, p);
                }
            }
            GestureEvent::Ended(p) => log::info!("Frame {:3}: Ended({:?})", frame, p),
        }
    }

    log::info!("scenario complete");
}

fn run_demo() {
    log::info!("running demo — mock camera, 30 frames");

    let mut camera = camera::MockCamera::new();
    let input = Box::new(LoggingInput::new());
    let mut orchestrator = Orchestrator::new(input);
    let mut sm = GestureStateMachine::new();

    if !orchestrator.initialize() {
        log::error!("failed to initialize orchestrator");
        return;
    }

    // Load some mock frames
    for _ in 0..5 {
        let frame = camera::Frame {
            buf: vec![0u8; 640 * 480 * 3],
            width: 640,
            height: 480,
            format: 0,
        };
        camera.push_frame(frame);
    }

    log::info!("running pipeline...");
    let frame_duration = std::time::Duration::from_micros(33_333);
    let start = std::time::Instant::now();

    for frame_num in 0..30 {
        let frame_start = std::time::Instant::now();

        if let Some(_frame) = camera.next_frame() {
            // Stub ML — no real landmarks
            let landmarks = ml::Landmarks([0.0; 63]);
            let pose = PoseClassifier::classify(&landmarks);
            let _event = sm.update(pose);

            orchestrator.process_frame(&landmarks);
        }

        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            std::thread::sleep(frame_duration - elapsed);
        }

        if frame_num % 10 == 0 {
            log::info!("frame {} elapsed={:.1}ms", frame_num, start.elapsed().as_secs_f64() * 1000.0);
        }
    }

    orchestrator.shutdown();
    log::info!("done — processed {} frames", 30);
}

fn run_playback(path: &PathBuf) {
    log::info!("playback: {}", path.display());

    let mut playback = match PlaybackProvider::from_json(path) {
        Ok(p) => p,
        Err(e) => {
            log::error!("failed to load recording: {}", e);
            return;
        }
    };

    let mut sm = GestureStateMachine::new();
    let input = Box::new(LoggingInput::new());
    let mut orchestrator = Orchestrator::new(input);

    if !orchestrator.initialize() {
        log::error!("failed to initialize orchestrator");
        return;
    }

    let frame_duration = std::time::Duration::from_micros(33_333);
    let _start = std::time::Instant::now();
    let mut frame_num = 0;

    while let Some(landmarks) = playback.next_landmarks() {
        let frame_start = std::time::Instant::now();

        let pose = PoseClassifier::classify(&landmarks);
        let event = sm.update(pose);

        match event {
            GestureEvent::None => {}
            GestureEvent::Started(p) => log::info!("Frame {:3}: Started({:?})", frame_num, p),
            GestureEvent::Held(p) => {
                if sm.event_count() <= 5 || frame_num % 30 == 0 {
                    log::debug!("Frame {:3}: Held({:?})", frame_num, p);
                }
            }
            GestureEvent::Ended(p) => log::info!("Frame {:3}: Ended({:?})", frame_num, p),
        }

        orchestrator.process_frame(&landmarks);

        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            std::thread::sleep(frame_duration - elapsed);
        }

        frame_num += 1;
    }

    orchestrator.shutdown();
    log::info!("playback complete — processed {} frames", frame_num);
}

fn record_scenario(scenario_name: &str, output: &PathBuf) {
    let scenario = match Scenario::from_name(scenario_name) {
        Some(s) => s,
        None => {
            log::error!("unknown scenario: {}", scenario_name);
            log::info!("available: idle, point, pinch, drag, click, jitter");
            return;
        }
    };

    let total = scenario.total_frames();
    log::info!("recording scenario: {} ({} frames) → {}", scenario_name, total, output.display());

    let mut frames: Vec<Vec<f32>> = Vec::with_capacity(total as usize);

    for frame in 0..total {
        let lm = get_landmarks_for_frame(&scenario, frame);
        let v = lm.to_vec();
        if frame == 0 {
            log::debug!("Frame 0 first 10: {:?}", &v[..10]);
        }
        frames.push(v);
    }

    let json = serde_json::to_string_pretty(&frames).unwrap();
    std::fs::write(output, json).unwrap();

    log::info!("recorded {} frames to {}", total, output.display());
}
