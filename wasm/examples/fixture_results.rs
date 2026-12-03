//! Native ABI result stream for cross-language fixture replay.
#![cfg_attr(rustfmt, rustfmt::skip)]
use core::error::Error;
use ricemath_pauli::{self as c, Pauli};
use ricemath_pauli_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};
type Result<T = ()> = core::result::Result<T, Box<dyn Error>>;
fn num(n: usize) -> Result<f64> { Ok(f64::from(u32::try_from(n)?)) }
fn text(s: &str) -> Result<Vec<f64>> {
    Ok(core::iter::once(num(s.len())?).chain(s.bytes().map(f64::from)).collect())
}
fn pauli(s: &str) -> Result<Vec<f64>> {
    let cut = s.find(['I', 'X', 'Y', 'Z']).ok_or("Pauli letters")?;
    let (sign, letters) = s.split_at(cut);
    let phase = ["+", "+i", "-", "-i"].iter().position(|v| *v == sign).ok_or("phase")?;
    let n = letters.len(); let w = n.div_ceil(64);
    let mut words = vec![0_u64; 2 * w];
    for (q, letter) in letters.chars().enumerate() {
        if matches!(letter, 'X' | 'Y') { *words.get_mut(q / 64).ok_or("x")? |= 1 << (q % 64); }
        if matches!(letter, 'Z' | 'Y') { *words.get_mut(w + q / 64).ok_or("z")? |= 1 << (q % 64); }
    }
    Ok([num(n)?, num(phase)?].into_iter().chain(words.into_iter().map(f64::from_bits)).collect())
}
fn tableau(s: &str) -> Result<Vec<f64>> {
    let rows = s.split(',').map(pauli).collect::<Result<Vec<_>>>()?;
    let n = rows.len() / 2;
    let mut out = vec![num(n)?]; let mut signs = vec![0_u64; (2 * n).div_ceil(64)];
    for (i, row) in rows.iter().enumerate() {
        out.extend(row.get(2..).ok_or("row words")?);
        if row.get(1) == Some(&2.0) { *signs.get_mut(i / 64).ok_or("sign")? |= 1 << (i % 64); }
    }
    out.extend(signs.into_iter().map(f64::from_bits)); Ok(out)
}
fn gates(s: &str) -> Result<Vec<f64>> {
    let mut out = Vec::new();
    for gate in s.split(';').filter(|v| *v != "-") {
        let mut parts = gate.split_whitespace();
        let kind = ["H", "S", "SDG", "X", "Y", "Z", "CX", "CZ", "SWAP"].iter()
            .position(|v| Some(*v) == parts.clone().next()).ok_or("gate")?;
        parts.next();
        out.extend([num(kind)?, parts.next().ok_or("a")?.parse()?, parts.next().unwrap_or("0").parse()?]);
    }
    Ok(out)
}
fn list(s: &str) -> Result<Vec<f64>> { let g = gates(s)?; Ok(core::iter::once(num(g.len() / 3)?).chain(g).collect()) }
fn bits(v: &[f64]) -> String { v.iter().map(|x| format!("{:016x}", x.to_bits())).collect::<Vec<_>>().join(",") }
struct Row<'a> { names: &'a [&'a str], cells: Vec<&'a str> }
impl Row<'_> {
    fn get(&self, key: &str) -> &str { self.names.iter().position(|s| *s == key)
        .and_then(|i| self.cells.get(i).copied()).unwrap_or("") }
    fn number(&self, key: &str) -> Result<f64> { Ok(self.get(key).parse()?) }
}
fn function(name: &str) -> Result<u32> {
    Ok(u32::try_from(FUNCTION_NAMES.iter().position(|n| n.to_bytes() == name.as_bytes()).ok_or("function")?)?)
}
#[rustfmt::skip]
fn arguments(file: &str, r: &Row<'_>) -> Result<(u32, Vec<f64>)> {
    let f = r.get("function");
    let a = r.get("a"); let b = r.get("b");
    let args = match file {
        "sizes" => vec![r.number("n")?],
        "paulis" => { let mut p = pauli(a)?; if !matches!(f, "weight" | "support") { p.extend(pauli(b)?); } p }
        "ops" => { let mut t = tableau(a)?; if f == "compose" { t.extend(tableau(b)?); }
            else if f == "conjugate" { t.extend(pauli(b)?); } t }
        "gates" => { let g = gates(r.get("gate"))?; let k = *g.first().ok_or("kind")?;
            let mut t = tableau(r.get("tableau"))?;
            t.extend(g.get(1..if k < 6.0 { 2 } else { 3 }).ok_or("indices")?);
            return Ok((function(&format!("apply_{}", r.get("gate").split_whitespace().next().ok_or("gate")?.to_lowercase().replace("sdg", "s_dag")))?, t)); }
        "tableaux" => { let mut t = tableau(r.get("tableau"))?;
            t.truncate(1 + 4 * r.get("n").parse::<usize>()? * r.get("n").parse::<usize>()?.div_ceil(64)); return Ok((22, t)); }
        "text" | "sparse_text" | "reversed_text" => {
            if f.starts_with("write") { pauli(r.get("input"))? } else {
                let mut t = text(r.get("input"))?;
                if f == "parse_tableau" { t.extend([1_048_576.0, 512.0]); }
                else { if f == "parse_pauli_sparse" { t.push(r.number("n")?); } t.push(257.0); } t }
        }
        "conjugate_inverse" => { let mut t = tableau(r.get("tableau"))?; t.extend(pauli(r.get("pauli"))?); t }
        "sqrt_gates" | "sqrt_pp" | "two_more" => { let mut t = tableau(r.get("tableau"))?;
            if file == "sqrt_gates" { t.push(r.number("q")?); } else { t.extend([r.number("a")?, r.number("b")?]); } t }
        "circuit_ops" => { let mut t = vec![r.number("n")?]; t.extend(list(r.get("circuit"))?); t }
        "propagate" => { let mut t = list(r.get("circuit"))?; t.extend(pauli(r.get("pauli"))?); t }
        "pauli_to_z" => if f.ends_with("bound") { vec![r.number("n")?] } else { pauli(r.get("pauli"))? },
        _ => return Err("fixture file".into()),
    };
    Ok((function(f)?, args))
}
#[rustfmt::skip]
fn expected(file: &str, r: &Row<'_>, f: u32) -> Result<Option<Vec<f64>>> {
    let o = if file == "conjugate_inverse" { r.get("out") } else { r.get("o") };
    if o == "ERROR" { return Ok(None); }
    let v = match f {
        0..=3 | 7 | 50 => vec![o.parse()?],
        10 | 11 => vec![if o == "true" { 1.0 } else if o == "false" { 0.0 } else { o.parse()? }],
        8 => o.split(',').filter(|s| !s.is_empty() && *s != "-").map(str::parse).collect::<core::result::Result<_, _>>()?,
        9 | 26 | 31 | 39 | 48 | 49 | 52 => pauli(o)?,
        54 => { let cut = o.find(['I','X','Y','Z']).ok_or("letters")?;
            pauli(&format!("{}{}", o.get(..cut).ok_or("prefix")?, o.get(cut..).ok_or("letters")?.chars().rev().collect::<String>()))? }
        12..=20 | 27 | 28 | 33 | 35..=38 | 42..=45 | 56..=60 => tableau(o)?,
        22 => vec![if r.get("symplectic") == "true" { 1.0 } else { 0.0 }],
        46 => gates(o)?,
        47 => { let g = gates(o)?; core::iter::once(num(g.len()/3)?).chain(g).collect() }
        51 => { let (g, target) = o.split_once('|').ok_or("target")?; let g = gates(g)?;
            [num(g.len()/3)?, target.parse()?].into_iter().chain(g).collect() }
        53 | 55 => o.bytes().map(f64::from).collect(),
        _ => return Err("expected result".into()),
    }; Ok(Some(v))
}
fn emit(w: &mut impl Write, kind: &str, f: u32, case: &str, args: &[f64], out: &[f64], status: i32, field: &str) -> Result {
    writeln!(w, "R\t{kind}\t{f}\t{case}\t{}\t{}\t{status}\t{field}", bits(args), bits(out))?; Ok(())
}
fn record(w: &mut impl Write, file: &str, r: &Row<'_>, case: &str, counts: &mut [usize; 2]) -> Result {
    let (f, args) = arguments(file, r)?; let want = expected(file, r, f)?;
    let mut out = Vec::new(); let got = call(f, &args, &mut out);
    let oversized = args.iter().any(|x| *x > 16_777_216.0);
    let (status, field, kind) = match got {
        Ok(()) => { assert_eq!(Some(bits(&out)), want.as_ref().map(|v| bits(v)), "{case}"); (0, String::new(), "fixture") }
        Err(Fault::Core(e)) => { assert!(want.is_none(), "{case}: {e:?}");
            let d = e.detail(); let field = d.field.iter().map(|b| b.to_ne_bytes()[0]).take_while(|b| *b != 0).collect();
            (d.code, String::from_utf8(field)?, "fixture") }
        Err(Fault::BadCall(why)) => { if !oversized || want.is_some() { return Err(format!("{case}: BadCall {why}").into()); }
            *counts.get_mut(1).ok_or("count")? += 1; (100, String::new(), "oversized-index") }
    };
    emit(w, kind, f, case, &args, &out, status, if field.is_empty() { "-" } else { &field })?;
    *counts.first_mut().ok_or("count")? += 1; Ok(())
}
fn native_random(w: &mut impl Write, r: &Row<'_>, case: &str) -> Result {
    let n = r.get("n").parse::<usize>()?;
    let mut stream = r.get("words_hex").split(',').filter(|s| *s != "-")
        .map(|s| u64::from_str_radix(s, 16)).collect::<core::result::Result<Vec<_>, _>>()?.into_iter();
    let mut p = Pauli::identity(n, vec![0; c::words(n)], vec![0; c::words(n)])?;
    let mut rng = || stream.next().unwrap_or(0);
    let f = function(r.get("function"))?;
    let got = if f == 40 { c::random::random_pauli(&mut p, &mut rng) } else { c::random::random_pauli_nonidentity(&mut p, &mut rng) };
    let want = r.get("text"); assert_eq!(got.is_err(), want.starts_with("ERR|"), "{case}");
    assert_eq!(p.to_string(), want.strip_prefix("ERR|").unwrap_or(want), "{case}");
    assert!(stream.next().is_none(), "{case}: unused random words");
    let (status, out, field) = match got {
        Ok(()) => (0, pauli(&p.to_string())?, "-"),
        Err(e) => (ricemath_pauli_capi::fault_of(&e, &["out", "rng"]).detail().code, Vec::new(), "rng"),
    };
    emit(w, "native-random", f, case, &[num(n)?, 0.0], &out, status, field)
}
fn run() -> Result {
    let mut w = io::BufWriter::new(io::stdout().lock()); let mut counts = [0; 2];
    macro_rules! fixtures { ($($dir:literal => [$($name:literal),*]),*) => { [$( $(($name, include_str!(concat!("../../tests/", $dir, "/", $name, ".tsv"))),)* )*] }; }
    for (file, data) in fixtures!("fixtures" => ["gates","ops","paulis","sizes","tableaux","text"],
        "data" => ["circuit_ops","conjugate_inverse","pauli_to_z","propagate","random_pauli","reversed_text","sparse_text","sqrt_gates","sqrt_pp","two_more"]) {
        let mut lines = data.lines().filter(|s| !s.starts_with('#') && !s.is_empty());
        let names: Vec<_> = lines.next().ok_or("header")?.split('\t').collect();
        for (i, line) in lines.enumerate() {
            let r = Row { names: &names, cells: line.split('\t').collect() }; let case = format!("{file}:{}", i+1);
            if file == "random_pauli" { native_random(&mut w, &r, &case)?; *counts.first_mut().ok_or("count")? += 1; }
            else { record(&mut w, file, &r, &case, &mut counts)?; }
        }
    }
    // These calls cover ABI operations with no dedicated fixture function row.
    for f in [4, 5, 6, 21, 23, 24, 25, 29, 30, 32, 34, 40, 41, 55] {
        let args = match f {
            24 => { let mut t = tableau("+XI,+IX,+ZI,+IZ")?; t.extend(gates("CX 0 1")?); t }
            25 => { let mut t = tableau("+X,+Z")?; t.extend(list("H 0;S 0")?); t }
            29 | 40 | 41 => vec![2.0, 0.0],
            30 | 34 => tableau("+Z,+X")?,
            32 | 55 => pauli("-iXYZ")?,
            _ => Vec::new(),
        };
        let mut out = Vec::new();
        let status = match call(f, &args, &mut out) {
            Ok(()) => 0,
            Err(Fault::BadCall(_)) if [4, 5, 6, 21, 23].contains(&f) => 100,
            Err(e) => return Err(format!("probe {f}: {e:?}").into()),
        };
        emit(&mut w, "probe", f, "coverage", &args, &out, status, "-")?;
        *counts.first_mut().ok_or("count")? += 1;
    }
    writeln!(w, "END {}", counts.first().ok_or("count")?)?; w.flush()?; Ok(())
}
fn main() -> Result { run() }
