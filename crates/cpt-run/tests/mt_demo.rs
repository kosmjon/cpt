//! The re-created CPT Multitasking Monitor (`mt/`) running a system of its own: the demo
//! (`mt/DEMO.MOL`) on the emulated CPT hardware, with no CPT program disk.
//!
//! The demo's main program sets up the page pool and the 100 Hz clock, becomes the first task
//! and starts three: a beeper (MTALERT, MTWAIT) and two writers sharing the printer through a
//! resource byte (MTRESOURCE). It is judged by what reaches the speaker and the printer.
use cpt_machine::cpt_printer::{render_text, CptPrinter};
use cpt_machine::{CptSystem, Pit8253, PrintWheel};

const FILES: [&str; 5] = ["DEMOVEC.MOL", "MTVECT.MOL", "MTCORE.MOL", "MTSERV.MOL", "DEMO.MOL"];

fn assemble() -> Vec<u8> {
    let dir = format!("{}/../../mt/", env!("CARGO_MANIFEST_DIR"));
    let read = |f: &str| std::fs::read_to_string(format!("{}{}", dir, f)).unwrap();
    let files: Vec<(String, String)> = FILES.iter().map(|f| (f.to_string(), read(f))).collect();
    let mut opts = mol80asm::Options::default();
    opts.library.add_text(&read("MTLIB.MOL")).unwrap();
    let out = mol80asm::build(&files, Some(&read("demo.lnk")), &opts);
    let img = out.image.clone().unwrap_or_else(|| panic!("{}", out.render_messages()));
    assert_eq!(img.origin, 0, "the demo starts at the reset address");
    img.bytes
}

/// Run the demo for `seconds` of emulated time; return the printout and the speaker's tones
/// (as frequencies, 0 = off).
fn run(seconds: u64) -> (String, Vec<u32>) {
    let mut sys = CptSystem::boot_program(&assemble()).expect("fits in bank 0");
    sys.run_cycles(seconds * 2_000_000);
    let (pit, printer) = (sys.pit, sys.printer);
    let m = &mut sys.exec.machine;
    let tones = m.device_mut(pit).unwrap().as_any_mut().downcast_mut::<Pit8253>().unwrap()
        .take_speaker()
        .iter()
        .map(|&(_, n)| if n == 0 { 0 } else { 2_000_000 / n })
        .collect();
    let log = m.device_mut(printer).unwrap().as_any_mut().downcast_mut::<CptPrinter>().unwrap().log.clone();
    (render_text(&log, &PrintWheel::ascii()), tones)
}

#[test]
fn two_tasks_share_the_printer_a_line_at_a_time() {
    let (text, _) = run(6);
    let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
    // The writers take turns, one line each, through the printer's resource byte; the main
    // program's line comes after all three tasks have ended.
    assert_eq!(
        lines,
        vec![
            "task 2, line 1: sharing the printer",
            "TASK 1, LINE 1: HELLO FROM MT",
            "task 2, line 2",
            "TASK 1, LINE 2",
            "task 2, line 3",
            "TASK 1, LINE 3",
            "ALL TASKS ENDED.",
        ],
        "printout:\n{}",
        text
    );
}

#[test]
fn the_beeper_and_the_main_program_sound_their_alerts() {
    let (_, tones) = run(6);
    // Alert 1 (2000 Hz, then 1000 Hz) three times from the beeper, then alert 3 (1600 Hz,
    // then 1333 Hz) from the main program.
    let alert1 = [2000, 0, 1000, 0];
    let alert3 = [1600, 0, 1333, 0];
    let want: Vec<u32> = [alert1, alert1, alert1, alert3].concat();
    assert_eq!(tones, want);
}
