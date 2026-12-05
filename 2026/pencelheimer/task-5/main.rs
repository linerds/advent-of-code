use itertools::{Itertools, repeat_n};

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

fn solve(seq: impl IntoIterator<Item = Button>) -> u64 {
    let num = |s: &str| s.parse::<u64>().unwrap();

    let s = seq.into_iter().fold(String::from("0"), |s, btn| match btn {
        Button::Number(d) if s == "0" => d,
        Button::Number(d) => s + &d,
        Button::MultiplyBy(k) => (num(&s) * k).to_string(),
        Button::DivideBy(k) => (num(&s) / k).to_string(),
        Button::Replace { a, b } => s.replace(&a, &b),
        Button::ToOct => format!("{:o}", num(&s)),
        Button::Backspace if s.len() == 1 => "0".into(),
        Button::Backspace => s[..s.len() - 1].into(),
    });

    num(&s)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("provide input file name")?;
    let input = std::fs::read_to_string(path)?;

    // NOTE: all ordered sequences of 3 key presses, repeats allowed. Snippet from the documentation
    // of the itertools::permutations
    let sum = repeat_n(keyboard::keys(&input)?, 3)
        .multi_cartesian_product()
        .map(solve)
        .unique()
        .sum::<u64>();

    println!("{sum}");

    Ok(())
}
