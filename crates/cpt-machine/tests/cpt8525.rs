//! The CPT 8525 program disk (`disk/cpt8515.img`, from "8515 program disk (8515_prgdisk).imd";
//! volume label 5621 8525 H2) boots on the same hardware model as the 8100 disks, with drive 2
//! empty, and takes typing.
//!
//! Two pieces of the model are there for it (see program-disk.md, "The 8525 program disk"):
//! the 8253's requests are held until acknowledged on 00H, and port 23H bit 4 reports an empty
//! drive. Without the first its tick handler nests until the stack overwrites the retrace
//! handler; without the second it shows "THE DISK IS NOT IN PLACE." and then wrecks memory.
//!
//! Needs `disk/cpt8515.img` (run `setup-disks.bat`); passes with a note if it is missing.

use cpt_machine::cpt_display::CptScreen;
use cpt_machine::cpt_system::{CptSystem, READ_DELAY_CYCLES};

fn row(s: &CptScreen, r: usize) -> String {
    s.rows.get(r).map(|row| row.iter().map(|c| c.code as char).collect::<String>()).unwrap_or_default()
}

fn tap(sys: &mut CptSystem, key: u8) {
    sys.keyboard().press(key);
    sys.run_cycles(60_000);
    sys.keyboard().release(key);
    sys.run_cycles(200_000);
}

#[test]
fn the_8525_disk_boots_to_its_editing_screen_and_takes_typing() {
    let path = format!("{}/../../disk/cpt8515.img", env!("CARGO_MANIFEST_DIR"));
    let Ok(image) = std::fs::read(&path) else {
        eprintln!("skipping: disk/cpt8515.img not found; run setup-disks.bat (python tools/setup_disks.py)");
        return;
    };
    let mut sys = CptSystem::boot(&image, READ_DELAY_CYCLES).expect("boots");
    sys.run_cycles(100_000_000);
    assert!(!sys.exec.is_terminally_halted(), "still running (pc {:04X})", sys.exec.cpu.pc);
    let s = sys.screen(64);
    assert_eq!(s.rows.len(), 47, "title, 45 rows, ruler");
    assert!(row(&s, 46).chars().all(|c| (0x80..=0x87).contains(&(c as u32))), "the ruler: {:?}", row(&s, 46));
    for &k in b"hi" {
        let (key, _shift) = cpt_machine::cpt_keyboard::key_for_char(k as char).expect("a key");
        tap(&mut sys, key);
    }
    sys.run_cycles(4_000_000);
    let s = sys.screen(64);
    assert!(row(&s, 45).starts_with("hi"), "typed on the typing line: {:?}", row(&s, 45));
}
