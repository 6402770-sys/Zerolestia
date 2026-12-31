//! Measures and bases inside search: `10 km en millas`, `72 f in c`, `2 gb a mb`, `255 en hex`, `0xff`.
use crate::{calc, search};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Of {
    Length,
    Weight,
    Heat,
    Time,
    Data,
    Rate,
    Speed,
    Area,
    Volume,
    Energy,
    Pressure,
}

/// How it is written in the answer, what it measures, how much of the first of its kind it is, where its zero lies,
/// and what else people call it. Names are in small letters and without accents.
type Unit = (&'static str, Of, f64, f64, &'static [&'static str]);

#[rustfmt::skip]
const UNITS: &[Unit] = &[
    ("m", Of::Length, 1.0, 0.0, &["metro", "metros", "metre", "metres", "meter", "meters", "metri"]),
    ("km", Of::Length, 1e3, 0.0, &["kilometro", "kilometros", "kilometre", "kilometres", "kilometer", "kilometers", "quilometro", "quilometros", "chilometro", "chilometri", "kms"]),
    ("cm", Of::Length, 1e-2, 0.0, &["centimetro", "centimetros", "centimetre", "centimetres", "centimeter", "centimeters", "zentimeter", "centimetri"]),
    ("mm", Of::Length, 1e-3, 0.0, &["milimetro", "milimetros", "millimetre", "millimetres", "millimeter", "millimeters", "millimetri"]),
    ("mi", Of::Length, 1609.344, 0.0, &["milla", "millas", "mile", "miles", "meile", "meilen", "milha", "milhas", "miglio", "miglia"]),
    ("yd", Of::Length, 0.9144, 0.0, &["yarda", "yardas", "yard", "yards", "jarda", "jardas"]),
    ("ft", Of::Length, 0.3048, 0.0, &["pie", "pies", "foot", "feet", "pied", "pieds", "fuss", "piede", "piedi", "'"]),
    ("in", Of::Length, 0.0254, 0.0, &["pulgada", "pulgadas", "inch", "inches", "pouce", "pouces", "zoll", "polegada", "polegadas", "pollice", "pollici", "\""]),
    ("nmi", Of::Length, 1852.0, 0.0, &["milla nautica", "millas nauticas", "nautical mile", "nautical miles"]),
    ("kg", Of::Weight, 1.0, 0.0, &["kilo", "kilos", "kilogramo", "kilogramos", "kilogram", "kilograms", "kilogramme", "kilogrammes", "quilo", "quilos", "chilo", "chili"]),
    ("g", Of::Weight, 1e-3, 0.0, &["gramo", "gramos", "gram", "grams", "gramme", "grammes", "gramm", "grama", "gramas", "grammo", "grammi", "gr"]),
    ("mg", Of::Weight, 1e-6, 0.0, &["miligramo", "miligramos", "milligram", "milligrams"]),
    ("t", Of::Weight, 1e3, 0.0, &["tonelada", "toneladas", "tonne", "tonnes", "tonnen"]),
    ("lb", Of::Weight, 0.453_592_37, 0.0, &["lbs", "libra", "libras", "pound", "pounds", "pfund", "libbra", "libbre"]),
    ("oz", Of::Weight, 0.028_349_523_125, 0.0, &["onza", "onzas", "ounce", "ounces", "unze", "unzen", "onca", "oncas"]),
    ("st", Of::Weight, 6.350_293_18, 0.0, &["stone", "stones"]),
    ("°C", Of::Heat, 1.0, 0.0, &["celsius", "centigrados", "grados", "grados celsius"]),
    ("°F", Of::Heat, 5.0 / 9.0, -32.0, &["fahrenheit", "grados fahrenheit"]),
    ("K", Of::Heat, 1.0, -273.15, &["kelvin"]),
    ("s", Of::Time, 1.0, 0.0, &["seg", "segundo", "segundos", "sec", "second", "seconds", "sekunde", "sekunden", "seconde", "secondes"]),
    ("ms", Of::Time, 1e-3, 0.0, &["milisegundo", "milisegundos", "millisecond", "milliseconds"]),
    ("min", Of::Time, 60.0, 0.0, &["minuto", "minutos", "minute", "minutes", "minuten", "minuti", "mins"]),
    ("h", Of::Time, 3600.0, 0.0, &["hs", "hora", "horas", "hour", "hours", "hr", "hrs", "stunde", "stunden", "heure", "heures", "ora", "ore"]),
    ("d", Of::Time, 86400.0, 0.0, &["dia", "dias", "day", "days", "tag", "tage", "jour", "jours", "giorno", "giorni"]),
    ("sem", Of::Time, 604_800.0, 0.0, &["semana", "semanas", "week", "weeks", "woche", "wochen", "semaine", "semaines", "settimana", "settimane", "wk"]),
    ("a", Of::Time, 31_557_600.0, 0.0, &["ano", "anos", "year", "years", "jahr", "jahre", "annee", "annees", "anno", "anni"]),
    // By the thousand; those with an i by 1024, which is how Windows counts and then calls them GB all the same.
    ("B", Of::Data, 1.0, 0.0, &["byte", "bytes", "octet", "octets"]),
    ("KB", Of::Data, 1e3, 0.0, &["kilobyte", "kilobytes"]),
    ("MB", Of::Data, 1e6, 0.0, &["mega", "megas", "megabyte", "megabytes"]),
    ("GB", Of::Data, 1e9, 0.0, &["giga", "gigas", "gigabyte", "gigabytes"]),
    ("TB", Of::Data, 1e12, 0.0, &["tera", "teras", "terabyte", "terabytes"]),
    ("KiB", Of::Data, 1024.0, 0.0, &["kibibyte", "kibibytes"]),
    ("MiB", Of::Data, 1_048_576.0, 0.0, &["mebibyte", "mebibytes"]),
    ("GiB", Of::Data, 1_073_741_824.0, 0.0, &["gibibyte", "gibibytes"]),
    ("TiB", Of::Data, 1_099_511_627_776.0, 0.0, &["tebibyte", "tebibytes"]),
    ("bit", Of::Data, 0.125, 0.0, &["bits"]),
    // Lines are sold by the thousand, whatever they carry.
    ("bps", Of::Rate, 1.0, 0.0, &["bit/s"]),
    ("kbps", Of::Rate, 1e3, 0.0, &["kbit/s"]),
    ("Mbps", Of::Rate, 1e6, 0.0, &["mbit/s"]),
    ("Gbps", Of::Rate, 1e9, 0.0, &["gbit/s"]),
    ("KB/s", Of::Rate, 8e3, 0.0, &["kbs"]),
    ("MB/s", Of::Rate, 8e6, 0.0, &["mbs"]),
    ("GB/s", Of::Rate, 8e9, 0.0, &["gbs"]),
    ("m/s", Of::Speed, 1.0, 0.0, &["metros por segundo", "meters per second"]),
    ("km/h", Of::Speed, 1.0 / 3.6, 0.0, &["kmh", "kph", "kilometros por hora", "kilometers per hour"]),
    ("mph", Of::Speed, 0.447_04, 0.0, &["mi/h", "millas por hora", "miles per hour"]),
    ("kn", Of::Speed, 1852.0 / 3600.0, 0.0, &["nudo", "nudos", "knot", "knots", "knoten", "kt"]),
    ("m²", Of::Area, 1.0, 0.0, &["metros cuadrados", "square meters", "square metres"]),
    ("km²", Of::Area, 1e6, 0.0, &["kilometros cuadrados", "square kilometers"]),
    ("cm²", Of::Area, 1e-4, 0.0, &["centimetros cuadrados"]),
    ("ft²", Of::Area, 0.092_903_04, 0.0, &["sqft", "pies cuadrados", "square feet"]),
    ("ha", Of::Area, 1e4, 0.0, &["hectarea", "hectareas", "hectare", "hectares", "hektar"]),
    ("ac", Of::Area, 4046.856_422_4, 0.0, &["acre", "acres"]),
    ("L", Of::Volume, 1.0, 0.0, &["litro", "litros", "litre", "litres", "liter", "liters", "litri"]),
    ("ml", Of::Volume, 1e-3, 0.0, &["mililitro", "mililitros", "milliliter", "milliliters", "cm3", "cc"]),
    ("m³", Of::Volume, 1e3, 0.0, &["metros cubicos", "cubic meters"]),
    ("gal", Of::Volume, 3.785_411_784, 0.0, &["galon", "galones", "gallon", "gallons"]),
    ("fl oz", Of::Volume, 0.029_573_529_562_5, 0.0, &["floz", "onza liquida", "onzas liquidas", "fluid ounce", "fluid ounces"]),
    ("cup", Of::Volume, 0.236_588_236_5, 0.0, &["cups", "taza", "tazas", "tasse", "tassen", "tasses"]),
    ("J", Of::Energy, 1.0, 0.0, &["joule", "joules", "julio", "julios"]),
    ("kJ", Of::Energy, 1e3, 0.0, &["kilojoule", "kilojoules", "kilojulios"]),
    ("cal", Of::Energy, 4.184, 0.0, &["caloria", "calorias", "calorie", "calories"]),
    ("kcal", Of::Energy, 4184.0, 0.0, &["kilocaloria", "kilocalorias", "kilocalorie", "kilocalories"]),
    ("kWh", Of::Energy, 3.6e6, 0.0, &["kilovatio hora", "kilowatt hour"]),
    ("Pa", Of::Pressure, 1.0, 0.0, &["pascal", "pascales"]),
    ("bar", Of::Pressure, 1e5, 0.0, &["bares", "bars"]),
    ("psi", Of::Pressure, 6894.757_293_168, 0.0, &[]),
    ("atm", Of::Pressure, 101_325.0, 0.0, &["atmosfera", "atmosferas", "atmosphere", "atmospheres"]),
];
const BASES: &[(u32, &str, &[&str])] =
    &[(16, "0x", &["hex", "hexadecimal", "hexa"]), (2, "0b", &["bin", "binary", "binario", "binaer"]), (8, "0o", &["oct", "octal"]), (10, "", &["dec", "decimal", "dezimal"])];
/// Between what there is and what it shall be.
const INTO: &[&str] = &[" -> ", " → ", " = ", " en ", " in ", " to ", " as ", " a ", " em ", " para ", " zu ", " w ", " na ", " do ", " v ", " в "];

#[derive(Debug, PartialEq)]
pub struct Answer {
    /// What is worth copying.
    pub value: String,
    /// And as it is read.
    pub text: String,
}

/// Small letters without accents, and nothing a unit can do without.
fn plain(s: &str) -> String {
    s.trim().chars().map(|c| match c { '²' => '2', '³' => '3', c => search::fold(c) }).filter(|c| *c != '°' && *c != 'º').collect::<String>().trim().to_string()
}
fn names(u: &'static Unit) -> impl Iterator<Item = String> {
    std::iter::once(plain(u.0)).chain(u.4.iter().map(|n| n.to_string()))
}
fn unit(name: &str) -> Option<&'static Unit> {
    UNITS.iter().find(|u| names(u).any(|n| n == name))
}
/// `10 km` or `2*(3+4)km`: how many, and of what.
fn measured(s: &str, comma: bool) -> Option<(f64, &'static Unit)> {
    let s = plain(s);
    // The longest name first: `5 km2` does not end in `2`, nor in `m2`.
    let (at, u) = UNITS
        .iter()
        .flat_map(|u| names(u).map(move |n| (n, u)))
        .filter_map(|(n, u)| Some((s.strip_suffix(&n)?.trim_end(), u)))
        .filter(|(before, _)| before.ends_with(|c: char| c.is_ascii_digit() || matches!(c, ')' | '%')))
        .min_by_key(|(before, _)| before.len())?;
    Some((number(at, comma)?, u))
}
/// The calculator takes no bare number for a calculation; here one is enough.
fn number(s: &str, comma: bool) -> Option<f64> {
    calc::eval(&format!("({s})+0"), comma)
}
fn literal(s: &str) -> Option<i64> {
    let s = plain(s);
    let (minus, s) = s.strip_prefix('-').map_or((false, s.as_str()), |r| (true, r));
    let (base, digits) = [(16, "0x"), (2, "0b"), (8, "0o")].iter().find_map(|(b, p)| Some((*b, s.strip_prefix(p)?)))?;
    i64::from_str_radix(digits, base).ok().map(|v| if minus { -v } else { v })
}
fn based(v: i64, base: u32) -> String {
    let n = v.unsigned_abs();
    let sign = if v < 0 { "-" } else { "" };
    match base {
        16 => format!("{sign}0x{n:X}"),
        2 => format!("{sign}0b{n:b}"),
        8 => format!("{sign}0o{n:o}"),
        _ => v.to_string(),
    }
}
/// Six digits that mean something; whole numbers stay whole.
fn show(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let places = (5 - v.abs().log10().floor() as i32).clamp(2, 14) as usize;
    let s = format!("{v:.places$}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0" } else { s }.to_string()
}

/// `comma`: as for the calculator.
pub fn convert(src: &str, comma: bool) -> Option<Answer> {
    let src = src.trim().trim_end_matches('=').trim();
    if src.len() > 200 {
        return None;
    }
    if let Some(v) = literal(src) {
        return Some(Answer { value: v.to_string(), text: v.to_string() });
    }
    let low = src.to_lowercase();
    if low.len() != src.len() || !src.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    INTO.iter().flat_map(|w| low.rmatch_indices(w).map(|(at, w)| (&src[..at], &src[at + w.len()..])).collect::<Vec<_>>()).find_map(|(from, to)| {
        let to = plain(to);
        if let Some((base, _, _)) = BASES.iter().find(|b| b.2.contains(&to.as_str())) {
            let v = literal(from).or_else(|| number(from, comma).filter(|v| *v == v.trunc() && v.abs() < 9e15).map(|v| v as i64))?;
            let s = based(v, *base);
            return Some(Answer { value: s.clone(), text: s });
        }
        let ((v, a), b) = (measured(from, comma)?, unit(&to)?);
        if a.1 != b.1 {
            return None;
        }
        // What lies between the two zeros counts only for temperatures.
        let value = show((v + a.3) * a.2 / b.2 - b.3);
        value.parse::<f64>().ok().filter(|v| v.is_finite())?;
        Some(Answer { text: format!("{value} {}", b.0), value })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn measures_become_others() {
        let ok = |s: &str, v: &str| assert_eq!(convert(s, true).map(|a| a.text).as_deref(), Some(v), "{s}");
        ok("10 km en millas", "6.21371 mi");
        ok("10km a mi", "6.21371 mi");
        ok("1 milla en km", "1.60934 km");
        ok("72 f en c", "22.2222 °C");
        ok("72°F in °C", "22.2222 °C");
        ok("0 c en k", "273.15 K");
        ok("-40 c en f", "-40 °F");
        ok("2 gb en mb", "2000 MB");
        ok("2 gib en mib", "2048 MiB");
        ok("1 tb en gib", "931.323 GiB");
        ok("100 mbps en mb/s", "12.5 MB/s");
        ok("5 km2 en m²", "5000000 m²");
        ok("6 pies en cm", "182.88 cm");
        ok("6 pulgadas en cm", "15.24 cm");
        ok("5 in in cm", "12.7 cm");
        ok("2*(3+4) kg to lb", "30.8647 lb");
        ok("1,5 h en min", "90 min");
        ok("100 km/h en m/s", "27.7778 m/s");
        ok("3 Días en horas", "72 h");
        ok("1 mm en km", "0.000001 km");
        ok("2 tazas en ml", "473.176 ml");
        for bad in ["10 km en kg", "10 km", "km en mi", "musica en casa", "10 en casa", "viaje a 5 km", "", "en", "10 km en ", "1/0 km en m"] {
            assert_eq!(convert(bad, true), None, "{bad}");
        }
    }
    #[test]
    fn numbers_in_other_bases() {
        let ok = |s: &str, v: &str| assert_eq!(convert(s, false).map(|a| a.value).as_deref(), Some(v), "{s}");
        ok("255 en hex", "0xFF");
        ok("0xff", "255");
        ok("0xFF in bin", "0b11111111");
        ok("-10 to binary", "-0b1010");
        ok("0b1010 en decimal", "10");
        ok("16*16 en hexadecimal", "0x100");
        ok("8 en octal", "0o10");
        for bad in ["1.5 en hex", "0x", "0xzz", "hex", "en hex"] {
            assert_eq!(convert(bad, false), None, "{bad}");
        }
    }
    #[test]
    fn no_two_units_share_a_name() {
        let mut all: Vec<String> = UNITS.iter().flat_map(names).collect();
        let n = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), n);
        assert!(all.iter().all(|n| *n == plain(n)), "{:?}", all.iter().find(|n| **n != plain(n)));
    }
}
