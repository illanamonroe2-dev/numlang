mod evaluator;
mod lexer;
mod parser;

use std::env;
use std::fs;
use std::io::{self, Write};
use evaluator::Interpreter;

fn run_source(source: &str, interpreter: &mut Interpreter) {
    let tokens = match lexer::tokenize(source) {
        Ok(t) => t,
        Err(err) => {
            eprintln!("Error lexer: {}", err);
            return;
        }
    };

    let ast = match parser::parse(tokens) {
        Ok(a) => a,
        Err(err) => {
            eprintln!("Error parser: {}", err);
            return;
        }
    };

    if let Err(err) = interpreter.eval_program(&ast) {
        eprintln!("Error runtime: {}", err);
    }
}

fn run_repl() {
    println!("Volo v0.3 — ketik 'exit' untuk keluar.");
    let mut interpreter = Interpreter::new();
    let stdin = io::stdin();

    loop {
        print!("volo> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if stdin.read_line(&mut input).unwrap_or(0) == 0 {
            break;
        }

        let trimmed = input.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "exit" || trimmed == "quit" {
            break;
        }

        run_source(trimmed, &mut interpreter);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 {
        let path = &args[1];
        match fs::read_to_string(path) {
            Ok(source) => {
                let mut interpreter = Interpreter::new();
                run_source(&source, &mut interpreter);
            }
            Err(err) => {
                eprintln!("Gagal membaca file '{}': {}", path, err);
            }
        }
    } else {
        run_repl();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval_to_outputs(source: &str) -> Result<Vec<String>, String> {
        let tokens = lexer::tokenize(source)?;
        let ast = parser::parse(tokens)?;
        let mut interpreter = Interpreter::new();
        interpreter.eval_program(&ast)?;
        Ok(interpreter.outputs().to_vec())
    }

    #[test]
    fn test_comments_and_precedence() {
        let src = "
            # Komentar satu baris penuh
            0 x = 2 + 3 * 4 # Komentar di akhir baris
            1 (x)
            1 (-x + 20)
        ";
        assert_eq!(eval_to_outputs(src).unwrap(), vec!["14", "6"]);
    }

    #[test]
    fn test_if_else() {
        let src = "
            0 a = 10
            2 (a > 5) {
                1 (100)
            } 3 {
                1 (200)
            }
            2 (a == 0) {
                1 (300)
            } 3 {
                1 (400)
            }
        ";
        assert_eq!(eval_to_outputs(src).unwrap(), vec!["100", "400"]);
    }

    #[test]
    fn test_while_fibonacci() {
        let src = "
            0 a = 0
            0 b = 1
            0 i = 0
            4 (i < 7) {
                1 (a)
                0 next = a + b
                0 a = b
                0 b = next
                0 i = i + 1
            }
        ";
        assert_eq!(
            eval_to_outputs(src).unwrap(),
            vec!["0", "1", "1", "2", "3", "5", "8"]
        );
    }

    #[test]
    fn test_strings_and_concat() {
        let src = r#"
            0 nama = "Lana"
            0 umur = 18
            1 ("Halo, " + nama + "!")
            1 ("Umur: " + umur)
            2 (nama == "Lana") {
                1 ("cocok")
            }
        "#;
        assert_eq!(
            eval_to_outputs(src).unwrap(),
            vec!["Halo, Lana!", "Umur: 18", "cocok"]
        );
    }

    #[test]
    fn test_functions_and_recursion() {
        let src = r#"
            6 faktorial(n) {
                2 (n <= 1) {
                    7 (1)
                }
                7 (n * faktorial(n - 1))
            }

            6 sapa(orang) {
                1 ("Halo " + orang)
            }

            8 sapa("Volo")
            1 (faktorial(5))
        "#;
        assert_eq!(eval_to_outputs(src).unwrap(), vec!["Halo Volo", "120"]);
    }

    #[test]
    fn test_division_by_zero_error() {
        let res = eval_to_outputs("1 (10 / 0)");
        assert!(res.is_err());
    }

    #[test]
    fn test_invalid_opcode_error() {
        let res = eval_to_outputs("9 (123)");
        assert!(res.is_err());
    }

    #[test]
    fn test_float_arithmetic_and_comparisons() {
        let src = r#"
            0 a = 0.5 + 1.25
            0 b = 5 / 2.0
            0 c = -1.5
            1 (a)
            1 (b)
            1 (b * 3)
            1 (c)
            1 (2 == 2.0)
            1 (3.5 > 3)
            1 ("Hasil: " + b)
        "#;
        assert_eq!(
            eval_to_outputs(src).unwrap(),
            vec!["1.75", "2.5", "7.5", "-1.5", "1", "1", "Hasil: 2.5"]
        );
    }

    #[test]
    fn test_float_division_by_zero_error() {
        assert!(eval_to_outputs("1 (10.0 / 0.0)").is_err());
        assert!(eval_to_outputs("1 (10 / 0.0)").is_err());
        assert!(eval_to_outputs("1 (10.5 / 0)").is_err());
    }

    #[test]
    fn test_array_literals_indexing_and_len() {
        let src = r#"
            0 arr = [10, 20, "tiga"]
            1 (arr[0])
            1 (len(arr))
            0 arr[1] = 99
            1 (arr)
            0 gabungan = [1, 2] + [3, 4]
            1 (gabungan)
            0 matrix = [[1, 2], [3, 4]]
            0 matrix[1][0] = 42
            1 (matrix[1][0])
            1 (len([]))
            1 (len("Volo"))
        "#;
        assert_eq!(
            eval_to_outputs(src).unwrap(),
            vec![
                "10",
                "3",
                "[10, 99, tiga]",
                "[1, 2, 3, 4]",
                "42",
                "0",
                "4",
            ]
        );
    }

    #[test]
    fn test_array_errors() {
        assert!(eval_to_outputs("0 a = [1, 2]\n1 (a[2])").is_err());
        assert!(eval_to_outputs("0 a = [1, 2]\n1 (a[-1])").is_err());
        assert!(eval_to_outputs("0 a = [1, 2]\n1 (a[0.5])").is_err());
        assert!(eval_to_outputs("0 a = [1, 2]\n0 a[5] = 10").is_err());
        assert!(eval_to_outputs("0 x = 10\n1 (x[0])").is_err());
        assert!(eval_to_outputs("1 (len(123))").is_err());
        assert!(eval_to_outputs("1 (len())").is_err());
    }
}