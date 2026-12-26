//! What to type on each kind of calculator, and what must come out. From the desktop app.

pub type Case = (&'static str, &'static str, &'static str);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// ES PLUS and ClassWiz EX and X models.
    Scientific,
    ClassWizCw,
    Fx5800,
    Ti30,
    Vintage,
    Hp48,
    Hp49,
    Ti84,
    Ti89,
}
use Kind::*;

include!("../../crates/vintage/src/cases.rs");

/// Name, expression and the number it must equal. Models without a key skip that row.
const ARITHMETIC: &[Case] = &[
    ("multiply", "7 * 8", "5 6"),
    ("subtract", "1 2 - 9", "3"),
    ("below zero", "9 - 1 2", "neg 3"),
    ("precedence", "2 + 3 * 4", "1 4"),
    ("brackets", "( 2 + 3 ) * 4", "2 0"),
    ("decimals", "0 . 1 + 0 . 2", "0 . 3"),
    ("fraction", "2 / 8", "1 / 4"),
    ("negative", "neg 5 + 3", "neg 2"),
    ("ten digits", "9 9 9 9 9 * 9 9 9 9 9", "9 9 9 9 8 0 0 0 0 1"),
    ("square", "1 2 sq", "1 4 4"),
    ("power", "2 pow 1 0", "1 0 2 4"),
];
const DEGREES: &[Case] = &[
    ("square root", "sqrt 1 4 4", "1 2"),
    ("sine", "sin 3 0", "1 / 2"),
    ("cosine", "cos 6 0", "1 / 2"),
    ("tangent", "tan 4 5", "1"),
    ("natural logarithm", "ln 1", "0"),
    ("logarithm", "log 1 0 0 0", "3"),
    ("exponent key", "2 exp 3", "2 0 0 0"),
    ("last answer", "1 + 2 = ans * 5", "1 5"),
];
const RADIANS: &[Case] = &[
    ("square root", "sqrt 1 4 4", "1 2"),
    ("sine and cosine", "( sin 1 ) sq + ( cos 1 ) sq", "1"),
    ("tangent", "tan 0", "0"),
    ("natural logarithm", "ln 1", "0"),
    ("logarithm", "log 1 0 0 0", "3"),
    ("exponent key", "2 exp 3", "2 0 0 0"),
];
const TI84: &[Case] = &[
    ("square root", "2ND x² 1 4 4 )", "1 2"),
    ("sine and cosine", "SIN 1 ) x² + COS 1 ) x²", "1"),
    ("tangent", "TAN 0 )", "0"),
    ("natural logarithm", "LN 1 )", "0"),
    ("logarithm", "LOG 1 0 0 0 )", "3"),
    ("exponent key", "2 2ND COMMA 3", "2 0 0 0"),
    ("last answer", "1 + 2 ENTER 2ND (-) * 5", "1 5"),
    (
        "list",
        "2ND ( 4 COMMA 5 2ND ) STO→ 2ND 1 ENTER 2ND 1 ( 2 )",
        "5",
    ),
];
const TI89: &[Case] = &[
    ("square root", "2ND * 1 4 4 )", "1 2"),
    ("big integer", "2 ^ 4 0", "1 0 9 9 5 1 1 6 2 7 7 7 6"),
    ("algebra", "X + X", "2 X"),
    ("symbolic power", "X * X * X", "X ^ 3"),
];
/// Reverse Polish: ENTER stands between the numbers.
const HP48: &[Case] = &[
    ("multiply", "7 ENTER 8 *", "5 6 ENTER"),
    ("subtract", "9 ENTER 1 2 -", "3 +/− ENTER"),
    ("stack order", "2 ENTER 3 ENTER 4 * +", "1 4 ENTER"),
    ("decimals", ". 1 ENTER . 2 +", ". 3 ENTER"),
    ("divide", "1 ENTER 8 /", ". 1 2 5 ENTER"),
    ("square root", "1 4 4 √x", "1 2 ENTER"),
    ("power", "2 ENTER 1 0 yˣ", "1 0 2 4 ENTER"),
    ("sine", "3 0 SIN", ". 5 ENTER"),
    ("cosine", "6 0 COS", ". 5 ENTER"),
    ("tangent", "4 5 TAN", "1 ENTER"),
    ("reciprocal", "4 1/x", ". 2 5 ENTER"),
    ("exponent key", "2 EEX 3 ENTER", "2 0 0 0 ENTER"),
];

impl Kind {
    pub fn of(id: &str) -> Self {
        match id {
            "fx-991cw" | "fx-810de-cw" => ClassWizCw,
            "fx-5800p" => Fx5800,
            "hp-48gx" => Hp48,
            "hp-49g" => Hp49,
            "ti-84-plus" => Ti84,
            "ti-89-titanium" => Ti89,
            _ if id.starts_with("fx-") => Scientific,
            _ if id.starts_with("ti-30x") => Ti30,
            _ => Vintage,
        }
    }

    /// Seconds of calculator time.
    pub fn boot_time(self) -> f64 {
        match self {
            Ti89 => 20.,
            Hp48 | Hp49 => 4.,
            ClassWizCw | Ti30 => 3.,
            _ => 2.,
        }
    }

    pub fn hold_time(self) -> f64 {
        match self {
            Ti84 => 0.06,
            Ti30 => 0.1,
            _ => 0.02,
        }
    }

    pub fn key_time(self) -> f64 {
        match self {
            Vintage => 2.,
            Hp48 | Hp49 | Ti89 => 0.5,
            Ti84 => 0.35,
            Ti30 => 0.4,
            _ => 0.15,
        }
    }

    pub fn answer_time(self) -> f64 {
        match self {
            Hp48 | Hp49 | Ti84 => 1.5,
            Ti89 => 3.,
            _ => 1.,
        }
    }

    pub fn boot_keys(self, id: &str) -> &'static str {
        match self {
            ClassWizCw => "OK",
            Fx5800 => "1",
            Vintage if matches!(id, "hp-12c" | "hp-15c" | "hp-16c") => "ON",
            Hp48 => "F",
            Hp49 => "F6 F6",
            Ti84 => "ON CLEAR",
            Ti89 => "ESC HOME CLEAR",
            _ => "",
        }
    }

    pub fn clear(self) -> &'static str {
        match self {
            Scientific | Fx5800 => "AC",
            // The first press only leaves an error message.
            ClassWizCw => "AC AC",
            Ti30 => "clear clear",
            Ti84 | Ti89 => "CLEAR",
            Vintage => "clear",
            Hp48 | Hp49 => "",
        }
    }

    pub fn enter(self) -> &'static str {
        match self {
            Hp48 | Vintage => "",
            _ => "=",
        }
    }

    pub fn recover(self) -> &'static str {
        match self {
            Ti84 => "2ND MODE CLEAR",
            Ti89 => "ESC CLEAR CLEAR",
            Hp48 | Hp49 => "ON",
            _ => self.clear(),
        }
    }

    /// Where answers appear, as fractions of the display.
    pub fn window(self) -> [f32; 4] {
        match self {
            // The first ES PLUS row holds the status marks.
            Scientific | ClassWizCw | Fx5800 => [0., 0.035, 1., 1.],
            Hp48 | Hp49 => [0., 0.3, 1., 0.885],
            // Down to the line above the entry line.
            Ti89 => [0., 0.15, 1., 0.825],
            _ => [0., 0., 1., 1.],
        }
    }

    /// Store 5, recall it plus 1, and the expected 6.
    pub fn storage(self) -> Option<[&'static str; 3]> {
        Some(match self {
            Scientific => ["5 M+", "1 + ALPHA M+", "6"],
            Hp48 => ["5 ENTER ' α A STO", "α A ENTER 1 +", "6 ENTER"],
            Hp49 => ["5 STO▶ ALPHA F1 =", "ALPHA F1 + 1", "6"],
            Ti84 => ["5 STO→ ALPHA MATH =", "ALPHA MATH + 1", "6"],
            Ti89 => ["5 STO Y =", "Y + 1", "6"],
            Ti30 => ["5 sto var enter", "var + 1", "6"],
            _ => return None,
        })
    }

    /// Keys that draw y = x² from the calculation screen.
    pub fn plot(self) -> Option<&'static str> {
        Some(match self {
            Ti84 => "Y= XTθn x² GRAPH",
            Ti89 => "◆ F1 ENTER X ^ 2 ENTER ◆ F3",
            // 'X^2' STEQ ERASE DRAX DRAW 7 FREEZE
            Hp48 => {
                "' α 1/x yˣ 2 ENTER α α SIN COS E ▼ SPC E ▶ A SIN E SPC D ▶ A 1/x SPC D ▶ A yˣ SPC 7 SPC F ▶ E E EEX E ENTER"
            }
            _ => return None,
        })
    }

    pub fn plot_window(self) -> [f32; 4] {
        match self {
            Ti89 => [0., 0.18, 1., 0.88],
            Hp48 => [0., 0.12, 1., 1.],
            _ => [0., 0., 1., 1.],
        }
    }

    /// Name, expression and the number it must equal. Models without a key skip that row.
    pub fn cases(self, id: &str) -> Vec<Case> {
        let more = match self {
            Vintage => return Vec::new(),
            Hp48 => return HP48.to_vec(),
            Hp49 => RADIANS,
            Ti84 => TI84,
            Ti89 => TI89,
            _ => DEGREES,
        };
        let mut cases = [ARITHMETIC, more].concat();
        for case in &mut cases {
            match (case.0, self) {
                // Most CW models ask for a base first.
                ("logarithm", ClassWizCw) if id != "fx-991cw" => {
                    case.1 = "log 1 0 Right 1 0 0 0";
                }
                // Shown as a fraction or a decimal depending on how it was found.
                ("sine", Ti30) => (case.1, case.2) = ("sin 3 0 ) * 2", "1"),
                ("cosine", Ti30) => (case.1, case.2) = ("cos 6 0 ) * 4", "2"),
                _ => {}
            }
        }
        cases
    }

    /// Printed labels that a shared name stands for, the preferred one first.
    pub fn labels(token: &str) -> Vec<&str> {
        let names: &[&str] = match token {
            "*" => &["*", "×"],
            "/" => &["/", "÷"],
            "-" => &["-", "−"],
            "." => &[".", ","],
            // Models with both keys use = to write equations.
            "=" => &["EXE", "ENTER", "enter", "="],
            "neg" => &["(-)", "(−)", "−x"],
            "sqrt" => &["Square Root", "sqrt", "√", "√x"],
            "sq" => &["x^2", "Square", "x²", "sq"],
            "pow" => &["^", "xʸ", "pow"],
            "sin" => &["sin", "SIN"],
            "cos" => &["cos", "COS"],
            "tan" => &["tan", "TAN"],
            "ln" => &["ln", "LN"],
            "log" => &["log", "LOG"],
            "exp" => &["*10^x", "*10", "EXP", "×10^x", "exp"],
            "ans" => &["Ans"],
            "clear" => &["CLx", "⌫", "BSP", "CLR", "clear"],
            _ => return vec![token],
        };
        names.to_vec()
    }
}

/// 1 + 2 on the digit displays.
pub fn vintage_sum(id: &str) -> &'static str {
    match id {
        "hp-16c" => "DEC 1 ENTER 2 +",
        _ if id.starts_with("hp-") => "1 ENTER 2 +",
        "sinclair-scientific" => "1 + 2 +",
        _ => "1 + 2 =",
    }
}

/// What a segment display must show.
#[derive(Debug)]
pub enum Want {
    Text(&'static str),
    Number(f64),
}

impl Want {
    pub fn matches(&self, text: &str) -> bool {
        match self {
            Self::Text(want) => text == *want,
            Self::Number(want) => {
                number(text).is_some_and(|got| (got - want).abs() <= want.abs() * 1e-6)
            }
        }
    }
}

/// Reads "-38.75", "417,403.0000", "14." and "1.0000 02".
pub fn number(text: &str) -> Option<f64> {
    let text = match text.strip_prefix('-') {
        Some(rest) => format!("-{}", rest.trim_start()),
        None => text.to_owned(),
    };
    let mut parts = text.split_whitespace();
    let value: f64 = parts.next()?.replace(',', "").parse().ok()?;
    match parts.next() {
        None => Some(value),
        Some(exponent) => Some(value * 10f64.powi(exponent.parse().ok()?)),
    }
}

/// Checks shared by a line of models, then the ones written for this model.
pub fn vintage(id: &str, known: impl Fn(&str) -> bool) -> Vec<(&'static str, Want)> {
    const RPN: &[(&str, f64)] = &[
        ("7 ENTER 8 ×", 56.),
        ("9 ENTER 1 2 −", -3.),
        ("1 0 ENTER 4 ÷", 2.5),
        ("2 ENTER 3 ENTER 4 × +", 14.),
        ("5 CHS ENTER 8 +", 3.),
        ("6 ENTER 7 clear 8 +", 14.),
    ];
    const ALGEBRAIC: &[(&str, f64)] = &[
        ("7 × 8 =", 56.),
        ("9 − 1 2 =", -3.),
        ("1 0 ÷ 4 =", 2.5),
        ("5 +/− + 8 =", 3.),
        ("6 + 7 CE 8 =", 14.),
        ("1 4 4 √x", 12.),
        ("4 1/x", 0.25),
        ("1 2 x²", 144.),
        ("2 yˣ 1 0 =", 1024.),
        ("( 2 + 3 ) × 4 =", 20.),
        ("3 0 sin", 0.5),
        ("6 0 cos", 0.5),
        ("4 5 tan", 1.),
    ];
    const STORE: (&str, f64) = ("4 2 STO 1 clear RCL 1", 42.);
    let mut out: Vec<(&'static str, Want)> = Vec::new();
    let mut add = |rows: &[(&'static str, f64)]| {
        for &(keys, value) in rows {
            if keys.split_whitespace().all(&known) {
                out.push((keys, Want::Number(value)));
            }
        }
    };
    match id {
        "sinclair-scientific" => {}
        "hp-80" => add(&[
            ("7 SAVE 8 ×", 56.),
            ("9 SAVE 1 2 −", -3.),
            ("1 0 SAVE 4 ÷", 2.5),
        ]),
        // Integer model.
        "hp-16c" => {}
        // These store without a register number.
        "hp-35" | "hp-35-early" => {
            add(RPN);
            add(&[
                ("4 2 STO clear RCL", 42.),
                ("1 4 4 √x", 12.),
                ("3 0 SIN", 0.5),
            ]);
        }
        "hp-70" => add(RPN),
        _ if id.starts_with("hp-") => {
            add(RPN);
            add(&[match id {
                "hp-21" => ("4 2 STO clear RCL", 42.),
                "hp-41c" | "hp-41cv" | "hp-41cx" => ("4 2 STO 0 1 clear RCL 0 1", 42.),
                _ => STORE,
            }]);
        }
        _ => {
            add(ALGEBRAIC);
            add(&[match id {
                "sr-52" | "ti-58" | "ti-58c" | "ti-59" => ("4 2 STO 0 1 CLR RCL 0 1", 42.),
                "sr-50" | "sr-50-early" | "sr-50a" => ("4 2 STO CLR RCL", 42.),
                _ => ("4 2 STO 1 CLR RCL 1", 42.),
            }]);
        }
    }
    for (ids, keys, want) in CASES {
        if ids.split(' ').any(|i| i == id) {
            out.push((keys, Want::Text(want)));
        }
    }
    out
}
