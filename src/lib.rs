pub mod evaluator;
pub mod lexer;
pub mod parser;

use evaluator::Interpreter;
use parser::{BinOp, Expr, Stmt};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

pub fn run_buffered(source: &str, input_text: &str) -> Result<String, String> {
    let tokens = lexer::tokenize(source).map_err(|e| format!("Error lexer: {}", e))?;
    let ast = parser::parse(tokens).map_err(|e| format!("Error parser: {}", e))?;
    let input_lines: Vec<String> = if input_text.is_empty() {
        Vec::new()
    } else {
        input_text.lines().map(|line| line.to_string()).collect()
    };
    let mut interpreter = Interpreter::new_buffered(input_lines);
    interpreter
        .eval_program(&ast)
        .map_err(|e| format!("Error runtime: {}", e))?;
    Ok(interpreter.outputs().join("\n"))
}

pub fn inspect_tokens(source: &str) -> Result<String, String> {
    let tokens = lexer::tokenize(source).map_err(|e| format!("Error lexer: {}", e))?;
    let lines: Vec<String> = tokens
        .iter()
        .enumerate()
        .map(|(idx, tok)| format!("{:>4}: {:?}", idx, tok))
        .collect();
    Ok(lines.join("\n"))
}

pub fn inspect_ast(source: &str) -> Result<String, String> {
    let tokens = lexer::tokenize(source).map_err(|e| format!("Error lexer: {}", e))?;
    let ast = parser::parse(tokens).map_err(|e| format!("Error parser: {}", e))?;
    Ok(format!("{:#?}", ast))
}

pub fn inspect_explain(source: &str) -> Result<String, String> {
    let tokens = lexer::tokenize(source).map_err(|e| format!("Error lexer: {}", e))?;
    let ast = parser::parse(tokens).map_err(|e| format!("Error parser: {}", e))?;
    Ok(explain_program(&ast))
}

pub fn explain_program(stmts: &[Stmt]) -> String {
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

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn wasm_run(source: &str, input_text: &str) -> Result<String, JsValue> {
    run_buffered(source, input_text).map_err(|e| JsValue::from_str(&e))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn wasm_tokens(source: &str) -> Result<String, JsValue> {
    inspect_tokens(source).map_err(|e| JsValue::from_str(&e))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn wasm_ast(source: &str) -> Result<String, JsValue> {
    inspect_ast(source).map_err(|e| JsValue::from_str(&e))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn wasm_explain(source: &str) -> Result<String, JsValue> {
    inspect_explain(source).map_err(|e| JsValue::from_str(&e))
}