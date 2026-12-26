//! Every calculator, used through the touchscreen as on the device. Needs the ROM folder:
//! `cargo test -p checks -- --include-ignored`

use calc_core::{Model, MODELS};
use checks::{
    cases::{self, Kind},
    screen::Screen,
    snapshot, Folder,
};
use ui::{Canvas, Shell, HEIGHT, WIDTH};

type Check = Result<(), String>;

struct Bench {
    id: &'static str,
    kind: Kind,
    keys: Vec<(&'static str, (i32, i32))>,
    shell: Shell<Folder>,
    px: Vec<u16>,
    /// The answer seen for each expected number.
    seen: Vec<(&'static str, Screen)>,
    error: Option<Screen>,
}

impl Bench {
    fn open(id: &str) -> Result<Self, String> {
        let model = Model::find(id).unwrap();
        let layout = ui::Layout::new(model);
        let mut bench = Self {
            id: model.id,
            kind: Kind::of(id),
            keys: layout
                .keys
                .iter()
                .map(|(k, r)| (k.label, r.center()))
                .collect(),
            shell: Shell::new(Folder::default()),
            px: vec![0; WIDTH * HEIGHT],
            seen: Vec::new(),
            error: None,
        };
        bench.enter()?;
        bench.run(bench.kind.boot_time())?;
        for key in bench.kind.boot_keys(id).split_whitespace() {
            bench.tap(key)?;
            bench.run(bench.kind.answer_time())?;
        }
        if bench.kind == Kind::Vintage
            && ["Error", "Pr Error", "MEMORY LOST"].contains(&bench.text().as_str())
        {
            bench.tap("clear")?;
        }
        Ok(bench)
    }

    /// Picks the calculator from the menu.
    fn enter(&mut self) -> Check {
        let index = MODELS.iter().position(|m| m.id == self.id).unwrap();
        self.finger(Some(Shell::<Folder>::row(index).center()))?;
        self.finger(None)?;
        match self.shell.calculator() {
            Some(_) => Ok(()),
            None => Err(self.shell.message().to_owned()),
        }
    }

    fn finger(&mut self, at: Option<(i32, i32)>) -> Check {
        self.shell.touch(at, &mut Canvas { px: &mut self.px });
        self.alive()
    }

    fn alive(&self) -> Check {
        match self.shell.message() {
            "" => Ok(()),
            message => Err(message.to_owned()),
        }
    }

    fn run(&mut self, seconds: f64) -> Check {
        for _ in 0..(seconds / 0.016).ceil() as u32 {
            // Drawing every frame would take most of the time, so only the last one is drawn.
            self.shell.run(16_000);
        }
        self.shell.tick(40_000, &mut Canvas { px: &mut self.px });
        self.alive()
    }

    fn place(&self, token: &str) -> Option<(i32, i32)> {
        let find = |label: &&str| self.keys.iter().rev().find(|k| k.0 == *label);
        Kind::labels(token).iter().find_map(find).map(|k| k.1)
    }

    fn tap(&mut self, token: &str) -> Check {
        let at = self
            .place(token)
            .ok_or_else(|| format!("no key for {token}"))?;
        // As quick as a finger or a touchpad can be: one frame.
        self.finger(Some(at))?;
        self.shell.run(16_000);
        self.finger(None)?;
        self.run(0.1 + self.kind.key_time())
    }

    fn keys(&mut self, tokens: &str) -> Check {
        tokens.split_whitespace().try_for_each(|t| self.tap(t))
    }

    fn has(&self, tokens: &str) -> bool {
        tokens.split_whitespace().all(|t| self.place(t).is_some())
    }

    fn text(&mut self) -> String {
        self.shell
            .calculator()
            .and_then(|c| c.text())
            .unwrap_or_default()
    }

    fn screen(&mut self) -> Screen {
        Screen::new(&self.shell.calculator().unwrap().picture())
    }

    fn eval(&mut self, expression: &str) -> Result<Option<Screen>, String> {
        self.keys(self.kind.clear())?;
        self.keys(expression)?;
        self.keys(self.kind.enter())?;
        self.run(self.kind.answer_time())?;
        let window = self.kind.window();
        Ok(self.screen().answer(window))
    }

    /// The answer must look exactly like the expected number typed on the same calculator.
    fn same(&mut self, expression: &str, expected: &'static str) -> Check {
        let result = self.compare(expression, expected);
        if result.is_err() {
            self.keys(self.kind.recover())?;
        }
        result
    }

    fn compare(&mut self, expression: &str, expected: &'static str) -> Check {
        let got = self.eval(expression)?.ok_or("no answer on the screen")?;
        let want = self.eval(expected)?.ok_or("no expected answer")?;
        if self.error.as_ref() == Some(&got) {
            return Err("error screen".into());
        }
        if got != want {
            return Err(format!("{expression} is not {expected}"));
        }
        let twin = self.seen.iter().find(|(e, s)| *e != expected && *s == got);
        if let Some((other, _)) = twin {
            return Err(format!("{expected} looks like {other}"));
        }
        self.seen.push((expected, got));
        Ok(())
    }

    fn vintage(&mut self, labels: &str) -> Result<String, String> {
        self.keys(labels)?;
        self.run(4.)?;
        Ok(self.text())
    }

    fn sum(&mut self) -> Check {
        match self.kind {
            Kind::Vintage => {
                let text = self.vintage(cases::vintage_sum(self.id))?;
                match cases::number(&text) {
                    Some(3.) => Ok(()),
                    _ if text == "3 d" && self.id == "hp-16c" => Ok(()),
                    _ => Err(format!("1 + 2 shows {text}")),
                }
            }
            Kind::Hp48 => self.same("1 ENTER 2 +", "3 ENTER"),
            _ => self.same("1 + 2", "3"),
        }
    }

    fn divide_by_zero(&mut self) -> Check {
        let (zero, plain) = match self.kind {
            Kind::Hp48 => ("1 ENTER 0 /", "1 ENTER"),
            _ => ("1 / 0", "0"),
        };
        let error = self.eval(zero)?;
        self.keys(self.kind.recover())?;
        if error == self.eval(plain)? {
            return Err("division by zero gives a number".into());
        }
        self.error = error;
        self.sum()
    }

    /// Closing writes a save. The calculator then comes back with the same display.
    fn reopen(&mut self) -> Check {
        self.keys(self.kind.clear())?;
        self.keys("1 2")?;
        let before = self.screen();
        self.finger(Some((40, 20)))?;
        self.finger(None)?;
        if self.shell.calculator().is_some() {
            return Err("Back did not close it".into());
        }
        // A write that lost power must leave the older save usable.
        self.enter()?;
        let old = self.shell.storage.slots.clone();
        self.finger(Some((40, 20)))?;
        self.finger(None)?;
        let slots = self.shell.storage.slots.iter_mut().zip(&old);
        let mut written: Vec<_> = slots.filter(|(new, old)| new != old).collect();
        let [(Some(half), _)] = &mut written[..] else {
            return Err(format!("closing wrote {} slots", written.len()));
        };
        half.truncate(half.len() / 2);
        self.enter()?;
        // The restored display is drawn from memory by the next run.
        self.run(1.)?;
        let after = self.screen();
        self.keys("3")?;
        if self.kind != Kind::Vintage && after == self.screen() {
            return Err("no reaction after opening it again".into());
        }
        // A blinking cursor may differ, so compare what was typed, not every dot.
        let shown = |s: &Screen| s.ink();
        if shown(&before).abs_diff(shown(&after)) > before.ink() / 3 + 40 {
            return Err(format!("{} dots became {}", before.ink(), after.ink()));
        }
        self.keys(self.kind.enter())?;
        self.keys(self.kind.recover())?;
        if self.kind == Kind::Vintage {
            self.keys("clear clear clear")?;
        }
        self.sum()
    }

    /// The power switch may cut the power at any time. A few seconds after the last key, nothing
    /// is lost.
    fn power_cut(&mut self) -> Check {
        self.keys(self.kind.clear())?;
        self.keys("1 2")?;
        self.run(6.)?;
        let before = self.screen();
        self.shell = Shell::new(std::mem::take(&mut self.shell.storage));
        self.enter()?;
        self.run(1.)?;
        let after = self.screen();
        if before.ink().abs_diff(after.ink()) > before.ink() / 3 + 40 {
            return Err(format!("{} dots became {}", before.ink(), after.ink()));
        }
        self.keys(self.kind.enter())?;
        self.keys(self.kind.recover())?;
        if self.kind == Kind::Vintage {
            self.keys("clear clear clear")?;
        }
        self.sum()
    }

    fn every_key(&mut self) -> Check {
        for (label, at) in self.keys.clone() {
            self.finger(Some(at)).map_err(|e| format!("{label}: {e}"))?;
            self.run(0.05)?;
            self.finger(None)?;
            self.run(self.kind.key_time().min(0.5))
                .map_err(|e| format!("{label}: {e}"))?;
        }
        *self = Self::open(self.id)?;
        self.sum()
    }
}

fn verify(id: &str) {
    let mut passed = 0;
    let mut failed = Vec::new();
    let mut add = |name: &str, result: Check| match result {
        Ok(()) => passed += 1,
        Err(e) => failed.push(format!("{name}: {e}")),
    };
    let mut bench = Bench::open(id).unwrap_or_else(|e| panic!("{id}: {e}"));
    let kind = bench.kind;
    add("sum", bench.sum());
    snapshot(id, &bench.px);
    if kind != Kind::Vintage {
        add("divide by zero", bench.divide_by_zero());
    }
    for (name, expression, expected) in kind.cases(id) {
        if bench.has(expression) && bench.has(expected) {
            add(name, bench.same(expression, expected));
        }
    }
    if kind == Kind::Vintage {
        for (labels, want) in cases::vintage(id, |t| bench.place(t).is_some()) {
            let result = Bench::open(id).and_then(|mut fresh| {
                let text = fresh.vintage(labels)?;
                match want.matches(&text) {
                    true => Ok(()),
                    false => Err(format!("shows {text}, not {want:?}")),
                }
            });
            add(labels, result);
        }
    }
    if let Some([store, recall, sum]) = kind.storage() {
        if bench.has(store) && bench.has(recall) {
            let result = bench
                .keys(kind.clear())
                .and_then(|()| bench.keys(store))
                .and_then(|()| bench.run(kind.answer_time()))
                .and_then(|()| bench.same(recall, sum));
            add("stored number", result);
        }
    }
    if let Some(keys) = kind.plot() {
        let result = Bench::open(id).and_then(|mut fresh| {
            for key in keys.split_whitespace() {
                fresh.tap(key)?;
                fresh.run(kind.answer_time())?;
            }
            fresh.run(4. * kind.answer_time())?;
            snapshot(&format!("{id}-plot"), &fresh.px);
            fresh.screen().is_mirrored(kind.plot_window())
        });
        add("plot", result);
    }
    add("close and open again", bench.reopen());
    add("power cut", bench.power_cut());
    add("every key", bench.every_key());
    println!("{id}: {passed} passed, {} failed", failed.len());
    assert!(failed.is_empty(), "{id}:\n{}", failed.join("\n"));
}

macro_rules! models {
    ($($name:ident $id:literal)*) => {
        $(#[test]
        #[ignore = "needs the ROM folder"]
        fn $name() {
            verify($id);
        })*

        #[test]
        fn every_model_has_a_test() {
            assert_eq!(MODELS.len(), [$($id),*].len());
            for model in &MODELS {
                assert!([$($id),*].contains(&model.id), "{}", model.id);
            }
        }
    };
}
models! {
    fx_991cw "fx-991cw"
    fx_810de_cw "fx-810de-cw"
    fx_991ex "fx-991ex"
    fx_991dex "fx-991dex-cy251f"
    fx_991es_plus "fx-570es-991esplus-2"
    fx_300es_plus "fx-300esplus-2"
    fx_5800p "fx-5800p"
    ti_30x_prio "ti-30x-prio-mathprint"
    ti_84_plus "ti-84-plus"
    ti_89_titanium "ti-89-titanium"
    ti_59 "ti-59"
    hp_48gx "hp-48gx"
    hp_49g "hp-49g"
    hp_41cx "hp-41cx"
    hp_12c "hp-12c"
    hp_15c "hp-15c"
    hp_16c "hp-16c"
    hp_35 "hp-35"
    sinclair_scientific "sinclair-scientific"
}

#[test]
fn menu() {
    let mut px = vec![0; WIDTH * HEIGHT];
    Shell::new(Folder::default()).tick(0, &mut Canvas { px: &mut px });
    snapshot("menu", &px);
}
