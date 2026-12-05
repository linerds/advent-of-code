use std::collections::HashSet;

#[derive(Debug, Clone)]
enum Button {
    Number(String),
    MultiplyBy(u64),
    DivideBy(u64),
    Replace { a: String, b: String },
    ToOct,
    Backspace,
}

peg::parser! {
    grammar keyboard() for str {
        rule _() = [' ' | '\t' | '\n']*
        rule digits() -> String = d:$(['0'..='9']+) { d.into() }
        rule num() -> u64 = d:digits() {? d.parse().or(Err("u64")) }

        rule inner() -> Button
            = "*" n:num()                 { Button::MultiplyBy(n) }
            / "/" n:num()                 { Button::DivideBy(n) }
            / a:digits() "->" b:digits()  { Button::Replace { a, b } }
            / "oct"                       { Button::ToOct }
            / "bksp"                      { Button::Backspace }
            / n:digits()                  { Button::Number(n) }

        rule button() -> Button = "[" b:inner() "]" { b }

        pub rule keys() -> Vec<Button> = _ b:(button() ** _) _ { b }
    }
}

fn num(s: &str) -> u64 {
    s.parse().unwrap()
}

fn press(s: &str, btn: &Button) -> String {
    let new = match btn {
        Button::Number(d) if s == "0" => d.clone(),
        Button::Number(d) => format!("{s}{d}"),
        Button::MultiplyBy(k) => (num(s) * k).to_string(),
        Button::DivideBy(k) => (num(s) / k).to_string(),
        Button::Replace { a, b } => s.replace(a, b),
        Button::ToOct => format!("{:o}", num(s)),
        Button::Backspace if s.len() == 1 => "0".into(),
        Button::Backspace => s[..s.len() - 1].into(),
    };

    if new.len() > 4 { s.into() } else { new }
}

fn step(keys: &[Button], start_screens: &HashSet<String>) -> HashSet<String> {
    start_screens
        .iter()
        .flat_map(|screen| keys.iter().map(|btn| press(screen, btn)))
        .collect()
}

fn solve(keys: &[Button], presses: Option<usize>) -> u64 {
    let mut start_screens = HashSet::from([String::from("0")]);

    let reachable = match presses {
        Some(n) => (0..n).fold(start_screens, |start_screens, _| step(keys, &start_screens)),
        None => {
            let mut seen = HashSet::new();
            while !start_screens.is_empty() {
                start_screens = step(keys, &start_screens)
                    .into_iter()
                    .filter(|s| seen.insert(s.clone()))
                    .collect();
            }
            seen
        }
    };

    reachable.iter().map(|s| num(s)).sum::<u64>()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("usage: <input> [true|false]")?;
    let all: bool = args.next().map(|s| s.parse()).transpose()?.unwrap_or(false);

    let input = std::fs::read_to_string(path)?;
    let keys = keyboard::keys(&input)?;

    let presses = if all { None } else { Some(3) };

    println!("{}", solve(&keys, presses));

    Ok(())
}
