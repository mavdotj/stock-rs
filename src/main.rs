mod parser;

fn main() {
    println!(
        "{:?}",
        parser::parse_program(
            r#"reverse|
        reverse;
    |

    fill|
        set 3;
        left;
        set 4;
    |
"#,
            "demo".into()
        )
        .unwrap()
    );
}
