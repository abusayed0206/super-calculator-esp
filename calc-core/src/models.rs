use alloc::vec::Vec;
use ex_machine::Guest;
use ex_panel::Key;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Family {
    /// ClassWiz EX, X and CW, fx-5800P and TI-30X MathPrint.
    Wiz(Guest),
    /// The second ES PLUS series.
    Plus,
    /// HP, TI and Sinclair models with digit displays.
    Vintage,
    Z80,
    M68k,
    Saturn,
}

pub struct Model {
    /// Folder of the ROM and the skin.
    pub id: &'static str,
    /// Printed names. A slash joins models that differ only in the solar cell.
    pub name: &'static str,
    pub family: Family,
}

const fn model(id: &'static str, name: &'static str, family: Family) -> Model {
    Model { id, name, family }
}

/// One entry and one version per calculator, in the order of the menu.
pub static MODELS: [Model; 19] = [
    model("fx-991cw", "Casio fx-991CW", Family::Wiz(Guest::Cw991)),
    model(
        "fx-810de-cw",
        "Casio fx-810DE CW",
        Family::Wiz(Guest::Cw991),
    ),
    model(
        "fx-991ex",
        "Casio fx-991EX / 570EX",
        Family::Wiz(Guest::Ex991),
    ),
    model(
        "fx-991dex-cy251f",
        "Casio fx-991DE X",
        Family::Wiz(Guest::X991DEX),
    ),
    model(
        "fx-570es-991esplus-2",
        "Casio fx-991ES PLUS / 570ES PLUS",
        Family::Plus,
    ),
    model("fx-300esplus-2", "Casio fx-300ES PLUS", Family::Plus),
    model("fx-5800p", "Casio fx-5800P", Family::Wiz(Guest::Fx5800)),
    model(
        "ti-30x-prio-mathprint",
        "TI-30X Prio MathPrint",
        Family::Wiz(Guest::Ti30xPrio),
    ),
    model("ti-84-plus", "TI-84 Plus", Family::Z80),
    model("ti-89-titanium", "TI-89 Titanium", Family::M68k),
    model("ti-59", "TI-59", Family::Vintage),
    model("hp-48gx", "HP 48GX", Family::Saturn),
    model("hp-49g", "HP 49G", Family::Saturn),
    model("hp-41cx", "HP-41CX", Family::Vintage),
    model("hp-12c", "HP-12C", Family::Vintage),
    model("hp-15c", "HP-15C", Family::Vintage),
    model("hp-16c", "HP-16C", Family::Vintage),
    model("hp-35", "HP-35", Family::Vintage),
    model(
        "sinclair-scientific",
        "Sinclair Scientific",
        Family::Vintage,
    ),
];

/// Keys that no emulator crate describes: `id,label,code,x,y,w,h`.
const KEYS: &str = include_str!("../keys.csv");

fn listed(id: &str) -> Vec<Key> {
    let rows = KEYS.lines().filter_map(|row| row.split_once(','));
    rows.filter(|(model, _)| *model == id)
        .map(|(_, fields)| {
            // Labels can contain commas. The five trailing fields are numeric.
            let mut f = fields.rsplitn(6, ',');
            let mut number = || f.next().unwrap().parse::<u16>().unwrap();
            let [h, w, y, x, code] = core::array::from_fn(|_| number());
            Key {
                label: f.next().unwrap(),
                code,
                rect: [x, y, w, h].map(f32::from),
            }
        })
        .collect()
}

fn floats<const N: usize>(numbers: [u16; N]) -> [f32; N] {
    numbers.map(f32::from)
}

impl Model {
    pub fn find(id: &str) -> Option<&'static Self> {
        MODELS.iter().find(|m| m.id == id)
    }

    /// Size of the skin and the display rectangle on it, in skin pixels.
    pub fn face(&self) -> ([f32; 2], [f32; 4]) {
        let graphing = |(size, lcd): ([u16; 2], [u16; 4])| (floats(size), floats(lcd));
        match self.family {
            Family::Wiz(Guest::Fx5800) => ([400., 787.], [55., 85., 288., 139.]),
            Family::Wiz(Guest::Ti30xPrio) => ([660., 1500.], [41., 140., 579., 230.]),
            Family::Wiz(Guest::Cw991) if self.id == "fx-810de-cw" => {
                ([284., 575.], [47., 98., 191., 62.])
            }
            Family::Wiz(Guest::Cw991) => (ex_panel::cw::SIZE, ex_panel::cw::LCD),
            Family::Wiz(Guest::X991DEX) => (ex_panel::regional_x::SIZE, ex_panel::regional_x::LCD),
            Family::Wiz(_) => ([ex_panel::WIDTH, ex_panel::HEIGHT], ex_panel::LCD),
            Family::Plus => (
                [ex_panel::WIDTH, ex_panel::HEIGHT],
                [126., 256., 384., 128.],
            ),
            Family::Vintage => graphing(vintage_machine::face(self.id)),
            Family::Z80 => graphing(ti_z80_machine::face(self.id)),
            Family::M68k => graphing(ti_68k_machine::face(self.id)),
            Family::Saturn => graphing(saturn_machine::face(self.id)),
        }
    }

    /// The part of the skin that shows the calculator, without empty margins.
    pub fn body(&self) -> [f32; 4] {
        match self.id {
            "fx-810de-cw" => [6., 0., 271., 563.],
            "fx-991ex" => [44., 36., 556., 1182.],
            // The picture is a sheet with more parts beside and below the calculator.
            "fx-991dex-cy251f" => [3., 2., 279., 592.],
            "fx-570es-991esplus-2" | "fx-300esplus-2" => [40., 46., 564., 1170.],
            "ti-30x-prio-mathprint" => [0., 0., 660., 1455.],
            "ti-84-plus" => [14., 14., 292., 606.],
            "ti-59" => [8., 4., 284., 528.],
            _ => {
                let [w, h] = self.face().0;
                [0., 0., w, h]
            }
        }
    }

    pub fn keys(&self) -> Vec<Key> {
        macro_rules! graphing {
            ($krate:ident) => {
                $krate::keys(self.id)
                    .map(|k| Key {
                        label: k.label,
                        code: k.code,
                        rect: floats(k.rect),
                    })
                    .collect()
            };
        }
        let copy = |k: &Key, label| Key {
            label,
            code: k.code,
            rect: k.rect,
        };
        match self.family {
            Family::Wiz(Guest::Fx5800 | Guest::Ti30xPrio) => listed(self.id),
            Family::Wiz(Guest::Cw991) if self.id == "fx-810de-cw" => listed(self.id),
            Family::Wiz(Guest::Cw991) => ex_panel::cw::KEYS
                .iter()
                .map(|k| copy(k, k.label))
                .collect(),
            // The same keys as the fx-991EX at other places, so it borrows their names.
            Family::Wiz(Guest::X991DEX) => ex_panel::regional_x::PANEL
                .iter()
                .zip(ex_panel::KEYS)
                .map(|(k, name)| copy(k, name.label))
                .collect(),
            Family::Wiz(_) => ex_panel::KEYS.iter().map(|k| copy(k, k.label)).collect(),
            Family::Plus => plus_machine::keys(self.id)
                .map(|k| Key {
                    label: k.label,
                    code: ex_panel::pack(k.code.0, k.code.1),
                    rect: floats(k.rect),
                })
                .collect(),
            Family::Vintage => graphing!(vintage_machine),
            Family::Z80 => graphing!(ti_z80_machine),
            Family::M68k => graphing!(ti_68k_machine),
            Family::Saturn => graphing!(saturn_machine),
        }
    }
}
