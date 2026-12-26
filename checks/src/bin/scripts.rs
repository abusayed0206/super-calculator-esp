//! Writes a key script per calculator for the speed test, `<folder>/<id>.txt`.

use calc_core::{Model, MODELS};
use checks::cases::Kind;
use std::fmt::Write;

fn slow(id: &str) -> &'static str {
    match id {
        "fx-991ex" | "fx-991dex-cy251f" => "Integral sin x ) Right 0 Up 1 =",
        "fx-570es-991esplus-2" => "Integral sin ALPHA ) ) Right 0 Up 1 =",
        "fx-5800p" | "fx-300esplus-2" => "tan sin 1 ) ) ^ 1 . 7 + ln 2 . 3 ) ^ 0 . 9 =",
        "fx-991cw" | "fx-810de-cw" => "tan sin 1 ) ) ^ 1 . 7 =",
        "ti-30x-prio-mathprint" => "tan 1 ) pow 1 . 7 enter",
        // Three functions together.
        "ti-84-plus" => "Y= SIN XTθn ) ENTER COS XTθn ) ENTER XTθn x² GRAPH",
        // expand((x+1)^20
        "ti-89-titanium" => "F2 3 ( X + 1 ) ^ 2 0 ) ENTER",
        "hp-48gx" => Kind::Hp48.plot().unwrap(),
        "hp-49g" => "2 yˣ 5 0 0 ENTER",
        "ti-59" => "7 yˣ 3 . 1 = lnx √x",
        "sinclair-scientific" => "2 + 3 ×",
        "hp-12c" => "3 0 n 1 i 1 0 0 0 PV PMT",
        "hp-16c" => "DEC 9 9 9 ENTER 7 ÷",
        _ => "9 SIN COS TAN √x",
    }
}

fn script(model: &Model) -> String {
    let kind = Kind::of(model.id);
    let keys = model.keys();
    let millis = |seconds: f64| (seconds * 1000.) as u32;
    let mut out = format!("{}\nrun {}\n", model.id, millis(kind.boot_time()));
    let press = |out: &mut String, tokens: &str, pause: f64| {
        for token in tokens.split_whitespace() {
            let find = |label: &&str| keys.iter().rev().find(|k| k.label == *label);
            let key = Kind::labels(token).iter().find_map(find);
            let key = key.unwrap_or_else(|| panic!("{}: no key for {token}", model.id));
            let (hold, after) = (millis(kind.hold_time()), millis(kind.key_time() + pause));
            writeln!(out, "key {} {hold} {after}", key.code).unwrap();
        }
    };
    press(&mut out, kind.boot_keys(model.id), kind.answer_time());
    out += "end start\n";
    press(&mut out, kind.clear(), 0.);
    let sum = match kind {
        Kind::Vintage => checks::cases::vintage_sum(model.id),
        Kind::Hp48 => "7 ENTER 8 *",
        _ => "7 * 8 =",
    };
    press(&mut out, sum, 0.);
    writeln!(out, "run {}\nend simple", millis(kind.answer_time())).unwrap();
    press(&mut out, kind.clear(), 0.);
    press(&mut out, slow(model.id), 0.);
    out + "run 8000\nend slow\nrun 10000\nend idle\n"
}

fn main() {
    let folder = std::env::args().nth(1).expect("the output folder");
    std::fs::create_dir_all(&folder).unwrap();
    for model in &MODELS {
        std::fs::write(format!("{folder}/{}.txt", model.id), script(model)).unwrap();
    }
}

#[test]
fn every_script_finds_its_keys() {
    for model in &MODELS {
        assert!(script(model).ends_with("end idle\n"));
    }
}
