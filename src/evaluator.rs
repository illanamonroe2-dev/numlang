use std::collections::HashMap;
use std::fmt;
use std::io::{self, Write};
use crate::parser::{BinOp, Expr, Stmt};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Str(String),
}

impl Value {
    fn is_truthy(&self) -> bool {
        match self {
            Value::Int(n) => *n != 0,
            Value::Str(s) => !s.is_empty(),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(n) => write!(f, "{}", n),
            Value::Str(s) => write!(f, "{}", s),
        }
    }
}

#[derive(Clone)]
struct FuncDef {
    params: Vec<String>,
    body: Vec<Stmt>,
}

enum Flow {
    Continue,
    Return(Value),
}

pub struct Interpreter {
    env: HashMap<String, Value>,
    functions: HashMap<String, FuncDef>,
    #[allow(dead_code)]
    outputs: Vec<String>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            env: HashMap::new(),
            functions: HashMap::new(),
            outputs: Vec::new(),
        }
    }

    #[cfg(test)]
    pub fn outputs(&self) -> &[String] {
        &self.outputs
    }

    pub fn eval_program(&mut self, stmts: &[Stmt]) -> Result<(), String> {
        self.eval_block(stmts)?;
        Ok(())
    }

    fn eval_block(&mut self, stmts: &[Stmt]) -> Result<Flow, String> {
        for stmt in stmts {
            if let Flow::Return(val) = self.eval_stmt(stmt)? {
                return Ok(Flow::Return(val));
            }
        }
        Ok(Flow::Continue)
    }

    fn eval_stmt(&mut self, stmt: &Stmt) -> Result<Flow, String> {
        match stmt {
            Stmt::Assign { name, value } => {
                let val = self.eval_expr(value)?;
                self.env.insert(name.clone(), val);
                Ok(Flow::Continue)
            }
            Stmt::Print(expr) => {
                let val = self.eval_expr(expr)?;
                let text = val.to_string();
                println!("{}", text);
                self.outputs.push(text);
                Ok(Flow::Continue)
            }
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let cond_val = self.eval_expr(cond)?;
                if cond_val.is_truthy() {
                    self.eval_block(then_branch)
                } else {
                    self.eval_block(else_branch)
                }
            }
            Stmt::While { cond, body } => {
                while self.eval_expr(cond)?.is_truthy() {
                    if let Flow::Return(val) = self.eval_block(body)? {
                        return Ok(Flow::Return(val));
                    }
                }
                Ok(Flow::Continue)
            }
            Stmt::Input(name) => {
                io::stdout().flush().ok();
                let mut input = String::new();
                io::stdin()
                    .read_line(&mut input)
                    .map_err(|e| format!("Gagal membaca input: {}", e))?;
                let trimmed = input.trim();
                let val = match trimmed.parse::<i64>() {
                    Ok(n) => Value::Int(n),
                    Err(_) => Value::Str(trimmed.to_string()),
                };
                self.env.insert(name.clone(), val);
                Ok(Flow::Continue)
            }
            Stmt::FuncDef { name, params, body } => {
                self.functions.insert(
                    name.clone(),
                    FuncDef {
                        params: params.clone(),
                        body: body.clone(),
                    },
                );
                Ok(Flow::Continue)
            }
            Stmt::Return(expr) => {
                let val = self.eval_expr(expr)?;
                Ok(Flow::Return(val))
            }
            Stmt::CallStmt { name, args } => {
                self.call_func(name, args)?;
                Ok(Flow::Continue)
            }
        }
    }

    fn call_func(&mut self, name: &str, args: &[Expr]) -> Result<Value, String> {
        let func = self
            .functions
            .get(name)
            .cloned()
            .ok_or_else(|| format!("Fungsi '{}' belum didefinisikan", name))?;

        if args.len() != func.params.len() {
            return Err(format!(
                "Fungsi '{}' butuh {} argumen, tapi dikasih {}",
                name,
                func.params.len(),
                args.len()
            ));
        }

        let mut arg_vals = Vec::with_capacity(args.len());
        for arg in args {
            arg_vals.push(self.eval_expr(arg)?);
        }

        let mut local_env = HashMap::new();
        for (param, val) in func.params.iter().zip(arg_vals) {
            local_env.insert(param.clone(), val);
        }

        let saved_env = std::mem::replace(&mut self.env, local_env);
        let result = self.eval_block(&func.body);
        self.env = saved_env;

        match result? {
            Flow::Return(val) => Ok(val),
            Flow::Continue => Ok(Value::Int(0)),
        }
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::Number(n) => Ok(Value::Int(*n)),
            Expr::StringLit(s) => Ok(Value::Str(s.clone())),
            Expr::Var(name) => self
                .env
                .get(name)
                .cloned()
                .ok_or_else(|| format!("Variabel '{}' belum didefinisikan", name)),
            Expr::UnaryMinus(inner) => match self.eval_expr(inner)? {
                Value::Int(n) => Ok(Value::Int(-n)),
                Value::Str(_) => Err("Tanda minus (-) tidak bisa dipakai untuk teks".to_string()),
            },
            Expr::Call { name, args } => self.call_func(name, args),
            Expr::Binary { left, op, right } => {
                let l = self.eval_expr(left)?;
                let r = self.eval_expr(right)?;
                match op {
                    BinOp::Add => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
                        (Value::Str(a), Value::Str(b)) => Ok(Value::Str(format!("{}{}", a, b))),
                        (Value::Str(a), Value::Int(b)) => Ok(Value::Str(format!("{}{}", a, b))),
                        (Value::Int(a), Value::Str(b)) => Ok(Value::Str(format!("{}{}", a, b))),
                    },
                    BinOp::Sub => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
                        _ => Err("Operator '-' hanya bisa dipakai untuk angka".to_string()),
                    },
                    BinOp::Mul => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
                        _ => Err("Operator '*' hanya bisa dipakai untuk angka".to_string()),
                    },
                    BinOp::Div => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => {
                            if b == 0 {
                                Err("Pembagian dengan nol tidak diperbolehkan".to_string())
                            } else {
                                Ok(Value::Int(a / b))
                            }
                        }
                        _ => Err("Operator '/' hanya bisa dipakai untuk angka".to_string()),
                    },
                    BinOp::Eq => Ok(Value::Int(if l == r { 1 } else { 0 })),
                    BinOp::NotEq => Ok(Value::Int(if l != r { 1 } else { 0 })),
                    BinOp::Lt => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(if a < b { 1 } else { 0 })),
                        _ => Err("Operator '<' hanya bisa dipakai untuk angka".to_string()),
                    },
                    BinOp::LtEq => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(if a <= b { 1 } else { 0 })),
                        _ => Err("Operator '<=' hanya bisa dipakai untuk angka".to_string()),
                    },
                    BinOp::Gt => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(if a > b { 1 } else { 0 })),
                        _ => Err("Operator '>' hanya bisa dipakai untuk angka".to_string()),
                    },
                    BinOp::GtEq => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(if a >= b { 1 } else { 0 })),
                        _ => Err("Operator '>=' hanya bisa dipakai untuk angka".to_string()),
                    },
                }
            }
        }
    }
}