mod evaluator;
mod lexer;
mod parser;

use std::env;
use std::fs;
use std::io::{self, Write};
use evaluator::Interpreter;
use parser::{BinOp, Expr, Stmt};

enum CliMode {
    Run,
    Tokens,
    Ast,
    Explain,
}

fn print_usage() {
    println!("Penggunaan Volo CLI:");
    println!("  volo                      Jalankan mode REPL interaktif");
    println!("  volo <file.vl>            Jalankan file sumber Volo");
    println!("  volo --tokens <file.vl>   Tampilkan hasil tokenisasi lexer");
    println!("  volo --ast <file.vl>      Tampilkan pohon AST hasil parser");
    println!("  volo --explain <file.vl>  Terjemahkan opcode Volo ke pseudocode");
    println!("  volo --help               Tampilkan bantuan ini");
}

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

fn run_with_mode(source: &str, mode: CliMode) {
    let tokens = match lexer::tokenize(source) {
        Ok(t) => t,
        Err(err) => {
            eprintln!("Error lexer: {}", err);
            return;
        }
    };

    if matches!(mode, CliMode::Tokens) {
        for (idx, tok) in tokens.iter().enumerate() {
            println!("{:>4}: {:?}", idx, tok);
        }
        return;
    }

    let ast = match parser::parse(tokens) {
        Ok(a) => a,
        Err(err) => {
            eprintln!("Error parser: {}", err);
            return;
        }
    };

    match mode {
        CliMode::Ast => {
            println!("{:#?}", ast);
        }
        CliMode::Explain => {
            println!("{}", explain_program(&ast));
        }
        CliMode::Run => {
            let mut interpreter = Interpreter::new();
            if let Err(err) = interpreter.eval_program(&ast) {
                eprintln!("Error runtime: {}", err);
            }
        }
        CliMode::Tokens => unreachable!(),
    }
}

fn explain_program(stmts: &[Stmt]) -> String {
    let mut lines = Vec::new();
    for stmt in stmts {
        explain_stmt(stmt, 0, &mut lines);
    }
    lines.join("\n")
}

fn explain_stmt(stmt: &Stmt, indent: usize, out: &mut Vec<String>) {
    let pad = "    ".repeat(indent);
    match stmt {
        Stmt::Assign { name, value } => {
            out.push(format!("{}let {} = {}", pad, name, explain_expr(value)));
        }
        Stmt::IndexAssign {
            name,
            indices,
            value,
        } => {
            let idx_str: String = indices
                .iter()
                .map(|i| format!("[{}]", explain_expr(i)))
                .collect();
            out.push(format!(
                "{}set {}{} = {}",
                pad,
                name,
                idx_str,
                explain_expr(value)
            ));
        }
        Stmt::Print(expr) => {
            out.push(format!("{}print({})", pad, explain_expr(expr)));
        }
        Stmt::If {
            cond,
            then_branch,
            else_branch,
        } => {
            out.push(format!("{}if ({}) {{", pad, explain_expr(cond)));
            for s in then_branch {
                explain_stmt(s, indent + 1, out);
            }
            if else_branch.is_empty() {
                out.push(format!("{}}}", pad));
            } else {
                out.push(format!("{}}} else {{", pad));
                for s in else_branch {
                    explain_stmt(s, indent + 1, out);
                }
                out.push(format!("{}}}", pad));
            }
        }
        Stmt::While { cond, body } => {
            out.push(format!("{}while ({}) {{", pad, explain_expr(cond)));
            for s in body {
                explain_stmt(s, indent + 1, out);
            }
            out.push(format!("{}}}", pad));
        }
        Stmt::Input(name) => {
            out.push(format!("{}input {}", pad, name));
        }
        Stmt::FuncDef { name, params, body } => {
            out.push(format!("{}fn {}({}) {{", pad, name, params.join(", ")));
            for s in body {
                explain_stmt(s, indent + 1, out);
            }
            out.push(format!("{}}}", pad));
        }
        Stmt::Return(expr) => {
            out.push(format!("{}return {}", pad, explain_expr(expr)));
        }
        Stmt::CallStmt { name, args } => {
            let arg_list: Vec<String> = args.iter().map(explain_expr).collect();
            out.push(format!("{}{}({})", pad, name, arg_list.join(", ")));
        }
    }
}

fn format_child_expr(expr: &Expr) -> String {
    match expr {
        Expr::Binary { .. } => format!("({})", explain_expr(expr)),
        _ => explain_expr(expr),
    }
}

fn explain_binop(op: &BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Mod => "%",
        BinOp::Eq => "==",
        BinOp::NotEq => "!=",
        BinOp::Lt => "<",
        BinOp::LtEq => "<=",
        BinOp::Gt => ">",
        BinOp::GtEq => ">=",
        BinOp::And => "&&",
        BinOp::Or => "||",
    }
}

fn explain_expr(expr: &Expr) -> String {
    match expr {
        Expr::Number(n) => n.to_string(),
        Expr::Float(f) => f.to_string(),
        Expr::StringLit(s) => format!("{:?}", s),
        Expr::Array(elements) => {
            let items: Vec<String> = elements.iter().map(explain_expr).collect();
            format!("[{}]", items.join(", "))
        }
        Expr::Var(name) => name.clone(),
        Expr::UnaryMinus(inner) => format!("-{}", format_child_expr(inner)),
        Expr::UnaryNot(inner) => format!("!{}", format_child_expr(inner)),
        Expr::Binary { left, op, right } => {
            format!(
                "{} {} {}",
                format_child_expr(left),
                explain_binop(op),
                format_child_expr(right)
            )
        }
        Expr::Call { name, args } => {
            let arg_list: Vec<String> = args.iter().map(explain_expr).collect();
            format!("{}({})", name, arg_list.join(", "))
        }
        Expr::Index { target, index } => {
            format!("{}[{}]", format_child_expr(target), explain_expr(index))
        }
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

    if args.len() == 1 {
        run_repl();
        return;
    }

    if args[1] == "--help" || args[1] == "-h" {
        print_usage();
        return;
    }

    let (mode, path) = if args[1].starts_with("--") {
        let mode = match args[1].as_str() {
            "--tokens" => CliMode::Tokens,
            "--ast" => CliMode::Ast,
            "--explain" => CliMode::Explain,
            other => {
                eprintln!("Flag tidak dikenal: '{}'", other);
                print_usage();
                return;
            }
        };
        if args.len() < 3 {
            eprintln!("Flag '{}' membutuhkan nama file .vl", args[1]);
            print_usage();
            return;
        }
        (mode, &args[2])
    } else {
        (CliMode::Run, &args[1])
    };

    match fs::read_to_string(path) {
        Ok(source) => run_with_mode(&source, mode),
        Err(err) => eprintln!("Gagal membaca file '{}': {}", path, err),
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

    #[test]
    fn test_modulo_and_logical_operators() {
        let src = r#"
            1 (10 % 3)
            1 (5.5 % 2.0)
            1 (1 && 1)
            1 (1 && 0)
            1 (0 || 1)
            1 (0 || 0)
            1 (!0)
            1 (!5)
            1 (0 && (10 / 0))
            1 (1 || (10 / 0))
            1 (10 % 2 == 0 && !0)
        "#;
        assert_eq!(
            eval_to_outputs(src).unwrap(),
            vec!["1", "1.5", "1", "0", "1", "0", "1", "0", "0", "1", "1"]
        );
    }

    #[test]
    fn test_builtin_push_pop_and_conversions() {
        let src = r#"
            0 a = [1, 2]
            8 push(a, 3)
            1 (a)
            1 (pop(a))
            1 (a)
            1 (int("42") + int(3.9))
            1 (float("2.5") + float(1))
            1 (str(123) + "!")
        "#;
        assert_eq!(
            eval_to_outputs(src).unwrap(),
            vec!["[1, 2, 3]", "3", "[1, 2]", "45", "3.5", "123!"]
        );
    }

    #[test]
    fn test_phase3_errors() {
        assert!(eval_to_outputs("1 (10 % 0)").is_err());
        assert!(eval_to_outputs("1 (10.0 % 0.0)").is_err());
        assert!(eval_to_outputs("0 a = []\n1 (pop(a))").is_err());
        assert!(eval_to_outputs("1 (int(\"abc\"))").is_err());
        assert!(eval_to_outputs("1 (float(\"xyz\"))").is_err());
        assert!(eval_to_outputs("6 push(x) { 7 (x) }").is_err());
    }

    #[test]
    fn test_explain_mode() {
        let src = r#"
            0 x = 10
            2 (x % 2 == 0) {
                1 ("genap")
            }
        "#;
        let tokens = lexer::tokenize(src).unwrap();
        let ast = parser::parse(tokens).unwrap();
        let explained = explain_program(&ast);
        assert_eq!(
            explained,
            "let x = 10\nif ((x % 2) == 0) {\n    print(\"genap\")\n}"
        );
    }
}