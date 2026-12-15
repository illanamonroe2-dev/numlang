use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::io::{self, Write};
use crate::parser::{BinOp, Expr, Stmt};

const BUILTIN_NAMES: &[&str] = &["len", "push", "pop", "int", "float", "str"];

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Str(String),
    Array(Vec<Value>),
}

impl Value {
    fn is_truthy(&self) -> bool {
        match self {
            Value::Int(n) => *n != 0,
            Value::Float(f) => *f != 0.0 && !f.is_nan(),
            Value::Str(s) => !s.is_empty(),
            Value::Array(items) => !items.is_empty(),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(n) => write!(f, "{}", n),
            Value::Float(n) => write!(f, "{}", n),
            Value::Str(s) => write!(f, "{}", s),
            Value::Array(items) => {
                let parts: Vec<String> = items.iter().map(|v| v.to_string()).collect();
                write!(f, "[{}]", parts.join(", "))
            }
        }
    }
}

fn values_equal(l: &Value, r: &Value) -> bool {
    match (l, r) {
        (Value::Int(a), Value::Float(b)) => (*a as f64) == *b,
        (Value::Float(a), Value::Int(b)) => *a == (*b as f64),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| values_equal(x, y))
        }
        _ => l == r,
    }
}

fn parse_index(val: Value) -> Result<usize, String> {
    match val {
        Value::Int(idx) => {
            if idx < 0 {
                Err(format!("Indeks array tidak boleh negatif: {}", idx))
            } else {
                Ok(idx as usize)
            }
        }
        _ => Err("Indeks array harus berupa bilangan bulat".to_string()),
    }
}

fn compare_nums<F, G>(
    l: &Value,
    r: &Value,
    cmp_int: F,
    cmp_float: G,
    op_str: &str,
) -> Result<Value, String>
where
    F: FnOnce(i64, i64) -> bool,
    G: FnOnce(f64, f64) -> bool,
{
    let res = match (l, r) {
        (Value::Int(a), Value::Int(b)) => cmp_int(*a, *b),
        (Value::Float(a), Value::Float(b)) => cmp_float(*a, *b),
        (Value::Int(a), Value::Float(b)) => cmp_float(*a as f64, *b),
        (Value::Float(a), Value::Int(b)) => cmp_float(*a, *b as f64),
        _ => {
            return Err(format!(
                "Operator '{}' hanya bisa dipakai untuk angka",
                op_str
            ));
        }
    };
    Ok(Value::Int(if res { 1 } else { 0 }))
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
    outputs: Vec<String>,
    inputs: Option<VecDeque<String>>,
    print_to_stdout: bool,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            env: HashMap::new(),
            functions: HashMap::new(),
            outputs: Vec::new(),
            inputs: None,
            print_to_stdout: true,
        }
    }

    pub fn new_buffered(input_lines: Vec<String>) -> Self {
        Self {
            env: HashMap::new(),
            functions: HashMap::new(),
            outputs: Vec::new(),
            inputs: Some(VecDeque::from(input_lines)),
            print_to_stdout: false,
        }
    }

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
            Stmt::IndexAssign {
                name,
                indices,
                value,
            } => {
                let new_val = self.eval_expr(value)?;
                let mut parsed_indices = Vec::with_capacity(indices.len());
                for idx_expr in indices {
                    let idx_val = self.eval_expr(idx_expr)?;
                    parsed_indices.push(parse_index(idx_val)?);
                }

                let mut current = self
                    .env
                    .get_mut(name)
                    .ok_or_else(|| format!("Variabel '{}' belum didefinisikan", name))?;

                for &idx in &parsed_indices {
                    match current {
                        Value::Array(items) => {
                            let len = items.len();
                            current = items.get_mut(idx).ok_or_else(|| {
                                format!(
                                    "Indeks array {} di luar batas (panjang array: {})",
                                    idx, len
                                )
                            })?;
                        }
                        _ => {
                            return Err(format!(
                                "Variabel '{}' bukan array atau tidak bisa diindeks",
                                name
                            ));
                        }
                    }
                }

                *current = new_val;
                Ok(Flow::Continue)
            }
            Stmt::Print(expr) => {
                let val = self.eval_expr(expr)?;
                let text = val.to_string();
                if self.print_to_stdout {
                    println!("{}", text);
                }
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
                let raw_input = if let Some(queue) = &mut self.inputs {
                    queue
                        .pop_front()
                        .ok_or_else(|| format!("Input untuk '{}' tidak tersedia", name))?
                } else {
                    io::stdout().flush().ok();
                    let mut input = String::new();
                    io::stdin()
                        .read_line(&mut input)
                        .map_err(|e| format!("Gagal membaca input: {}", e))?;
                    input
                };
                let trimmed = raw_input.trim();
                let val = if let Ok(n) = trimmed.parse::<i64>() {
                    Value::Int(n)
                } else if let Ok(f) = trimmed.parse::<f64>() {
                    if f.is_finite() {
                        Value::Float(f)
                    } else {
                        Value::Str(trimmed.to_string())
                    }
                } else {
                    Value::Str(trimmed.to_string())
                };
                self.env.insert(name.clone(), val);
                Ok(Flow::Continue)
            }
            Stmt::FuncDef { name, params, body } => {
                if BUILTIN_NAMES.contains(&name.as_str()) {
                    return Err(format!(
                        "Nama fungsi '{}' sudah dipakai sebagai fungsi bawaan",
                        name
                    ));
                }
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
        match name {
            "len" => {
                if args.len() != 1 {
                    return Err(format!(
                        "Fungsi 'len' butuh 1 argumen, tapi dikasih {}",
                        args.len()
                    ));
                }
                let val = self.eval_expr(&args[0])?;
                return match val {
                    Value::Array(items) => Ok(Value::Int(items.len() as i64)),
                    Value::Str(s) => Ok(Value::Int(s.chars().count() as i64)),
                    _ => Err("Fungsi 'len' hanya bisa dipakai untuk array atau teks".to_string()),
                };
            }
            "push" => {
                if args.len() != 2 {
                    return Err(format!(
                        "Fungsi 'push' butuh 2 argumen (array, nilai), tapi dikasih {}",
                        args.len()
                    ));
                }
                let item = self.eval_expr(&args[1])?;
                if let Expr::Var(var_name) = &args[0] {
                    let target = self
                        .env
                        .get_mut(var_name)
                        .ok_or_else(|| format!("Variabel '{}' belum didefinisikan", var_name))?;
                    return match target {
                        Value::Array(items) => {
                            items.push(item);
                            Ok(Value::Array(items.clone()))
                        }
                        _ => Err("Argumen pertama 'push' harus berupa array".to_string()),
                    };
                }
                let target = self.eval_expr(&args[0])?;
                return match target {
                    Value::Array(mut items) => {
                        items.push(item);
                        Ok(Value::Array(items))
                    }
                    _ => Err("Argumen pertama 'push' harus berupa array".to_string()),
                };
            }
            "pop" => {
                if args.len() != 1 {
                    return Err(format!(
                        "Fungsi 'pop' butuh 1 argumen (array), tapi dikasih {}",
                        args.len()
                    ));
                }
                if let Expr::Var(var_name) = &args[0] {
                    let target = self
                        .env
                        .get_mut(var_name)
                        .ok_or_else(|| format!("Variabel '{}' belum didefinisikan", var_name))?;
                    return match target {
                        Value::Array(items) => items
                            .pop()
                            .ok_or_else(|| "Tidak bisa pop dari array kosong".to_string()),
                        _ => Err("Argumen 'pop' harus berupa array".to_string()),
                    };
                }
                let target = self.eval_expr(&args[0])?;
                return match target {
                    Value::Array(mut items) => items
                        .pop()
                        .ok_or_else(|| "Tidak bisa pop dari array kosong".to_string()),
                    _ => Err("Argumen 'pop' harus berupa array".to_string()),
                };
            }
            "int" => {
                if args.len() != 1 {
                    return Err(format!(
                        "Fungsi 'int' butuh 1 argumen, tapi dikasih {}",
                        args.len()
                    ));
                }
                let val = self.eval_expr(&args[0])?;
                return match val {
                    Value::Int(n) => Ok(Value::Int(n)),
                    Value::Float(f) => Ok(Value::Int(f as i64)),
                    Value::Str(s) => {
                        let trimmed = s.trim();
                        if let Ok(n) = trimmed.parse::<i64>() {
                            Ok(Value::Int(n))
                        } else if let Ok(f) = trimmed.parse::<f64>() {
                            if f.is_finite() {
                                Ok(Value::Int(f as i64))
                            } else {
                                Err(format!("Tidak bisa mengubah '{}' menjadi int", s))
                            }
                        } else {
                            Err(format!("Tidak bisa mengubah '{}' menjadi int", s))
                        }
                    }
                    Value::Array(_) => Err("Tidak bisa mengubah array menjadi int".to_string()),
                };
            }
            "float" => {
                if args.len() != 1 {
                    return Err(format!(
                        "Fungsi 'float' butuh 1 argumen, tapi dikasih {}",
                        args.len()
                    ));
                }
                let val = self.eval_expr(&args[0])?;
                return match val {
                    Value::Int(n) => Ok(Value::Float(n as f64)),
                    Value::Float(f) => Ok(Value::Float(f)),
                    Value::Str(s) => {
                        let trimmed = s.trim();
                        match trimmed.parse::<f64>() {
                            Ok(f) if f.is_finite() => Ok(Value::Float(f)),
                            _ => Err(format!("Tidak bisa mengubah '{}' menjadi float", s)),
                        }
                    }
                    Value::Array(_) => Err("Tidak bisa mengubah array menjadi float".to_string()),
                };
            }
            "str" => {
                if args.len() != 1 {
                    return Err(format!(
                        "Fungsi 'str' butuh 1 argumen, tapi dikasih {}",
                        args.len()
                    ));
                }
                let val = self.eval_expr(&args[0])?;
                return Ok(Value::Str(val.to_string()));
            }
            _ => {}
        }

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
            Expr::Float(f) => Ok(Value::Float(*f)),
            Expr::StringLit(s) => Ok(Value::Str(s.clone())),
            Expr::Array(elements) => {
                let mut items = Vec::with_capacity(elements.len());
                for elem in elements {
                    items.push(self.eval_expr(elem)?);
                }
                Ok(Value::Array(items))
            }
            Expr::Var(name) => self
                .env
                .get(name)
                .cloned()
                .ok_or_else(|| format!("Variabel '{}' belum didefinisikan", name)),
            Expr::UnaryMinus(inner) => match self.eval_expr(inner)? {
                Value::Int(n) => Ok(Value::Int(-n)),
                Value::Float(f) => Ok(Value::Float(-f)),
                Value::Str(_) => Err("Tanda minus (-) tidak bisa dipakai untuk teks".to_string()),
                Value::Array(_) => Err("Tanda minus (-) tidak bisa dipakai untuk array".to_string()),
            },
            Expr::UnaryNot(inner) => {
                let val = self.eval_expr(inner)?;
                Ok(Value::Int(if val.is_truthy() { 0 } else { 1 }))
            }
            Expr::Call { name, args } => self.call_func(name, args),
            Expr::Index { target, index } => {
                let target_val = self.eval_expr(target)?;
                let idx_val = self.eval_expr(index)?;
                let idx = parse_index(idx_val)?;
                match target_val {
                    Value::Array(items) => items.get(idx).cloned().ok_or_else(|| {
                        format!(
                            "Indeks array {} di luar batas (panjang array: {})",
                            idx,
                            items.len()
                        )
                    }),
                    _ => Err("Indeks hanya bisa dipakai pada array".to_string()),
                }
            }
            Expr::Binary { left, op, right } => {
                if *op == BinOp::And {
                    let l = self.eval_expr(left)?;
                    if !l.is_truthy() {
                        return Ok(Value::Int(0));
                    }
                    let r = self.eval_expr(right)?;
                    return Ok(Value::Int(if r.is_truthy() { 1 } else { 0 }));
                }
                if *op == BinOp::Or {
                    let l = self.eval_expr(left)?;
                    if l.is_truthy() {
                        return Ok(Value::Int(1));
                    }
                    let r = self.eval_expr(right)?;
                    return Ok(Value::Int(if r.is_truthy() { 1 } else { 0 }));
                }

                let l = self.eval_expr(left)?;
                let r = self.eval_expr(right)?;
                match op {
                    BinOp::Add => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
                        (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
                        (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 + b)),
                        (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a + b as f64)),
                        (Value::Array(mut a), Value::Array(b)) => {
                            a.extend(b);
                            Ok(Value::Array(a))
                        }
                        (Value::Str(a), other) => Ok(Value::Str(format!("{}{}", a, other))),
                        (other, Value::Str(b)) => Ok(Value::Str(format!("{}{}", other, b))),
                        _ => Err(
                            "Operator '+' hanya bisa dipakai untuk angka, teks, atau array"
                                .to_string(),
                        ),
                    },
                    BinOp::Sub => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
                        (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
                        (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 - b)),
                        (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a - b as f64)),
                        _ => Err("Operator '-' hanya bisa dipakai untuk angka".to_string()),
                    },
                    BinOp::Mul => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
                        (Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
                        (Value::Int(a), Value::Float(b)) => Ok(Value::Float(a as f64 * b)),
                        (Value::Float(a), Value::Int(b)) => Ok(Value::Float(a * b as f64)),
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
                        (Value::Float(a), Value::Float(b)) => {
                            if b == 0.0 {
                                Err("Pembagian dengan nol tidak diperbolehkan".to_string())
                            } else {
                                Ok(Value::Float(a / b))
                            }
                        }
                        (Value::Int(a), Value::Float(b)) => {
                            if b == 0.0 {
                                Err("Pembagian dengan nol tidak diperbolehkan".to_string())
                            } else {
                                Ok(Value::Float(a as f64 / b))
                            }
                        }
                        (Value::Float(a), Value::Int(b)) => {
                            if b == 0 {
                                Err("Pembagian dengan nol tidak diperbolehkan".to_string())
                            } else {
                                Ok(Value::Float(a / b as f64))
                            }
                        }
                        _ => Err("Operator '/' hanya bisa dipakai untuk angka".to_string()),
                    },
                    BinOp::Mod => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => {
                            if b == 0 {
                                Err("Modulo dengan nol tidak diperbolehkan".to_string())
                            } else {
                                Ok(Value::Int(a % b))
                            }
                        }
                        (Value::Float(a), Value::Float(b)) => {
                            if b == 0.0 {
                                Err("Modulo dengan nol tidak diperbolehkan".to_string())
                            } else {
                                Ok(Value::Float(a % b))
                            }
                        }
                        (Value::Int(a), Value::Float(b)) => {
                            if b == 0.0 {
                                Err("Modulo dengan nol tidak diperbolehkan".to_string())
                            } else {
                                Ok(Value::Float(a as f64 % b))
                            }
                        }
                        (Value::Float(a), Value::Int(b)) => {
                            if b == 0 {
                                Err("Modulo dengan nol tidak diperbolehkan".to_string())
                            } else {
                                Ok(Value::Float(a % b as f64))
                            }
                        }
                        _ => Err("Operator '%' hanya bisa dipakai untuk angka".to_string()),
                    },
                    BinOp::Eq => Ok(Value::Int(if values_equal(&l, &r) { 1 } else { 0 })),
                    BinOp::NotEq => Ok(Value::Int(if !values_equal(&l, &r) { 1 } else { 0 })),
                    BinOp::Lt => compare_nums(&l, &r, |a, b| a < b, |a, b| a < b, "<"),
                    BinOp::LtEq => compare_nums(&l, &r, |a, b| a <= b, |a, b| a <= b, "<="),
                    BinOp::Gt => compare_nums(&l, &r, |a, b| a > b, |a, b| a > b, ">"),
                    BinOp::GtEq => compare_nums(&l, &r, |a, b| a >= b, |a, b| a >= b, ">="),
                    BinOp::And | BinOp::Or => unreachable!(),
                }
            }
        }
    }
}