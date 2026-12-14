use crate::lexer::Token;

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum Expr {
    Number(i64),
    Float(f64),
    StringLit(String),
    Array(Vec<Expr>),
    Var(String),
    UnaryMinus(Box<Expr>),
    UnaryNot(Box<Expr>),
    Binary {
        left: Box<Expr>,
        op: BinOp,
        right: Box<Expr>,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
    Index {
        target: Box<Expr>,
        index: Box<Expr>,
    },
}

#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    And,
    Or,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum Stmt {
    Assign {
        name: String,
        value: Expr,
    },
    IndexAssign {
        name: String,
        indices: Vec<Expr>,
        value: Expr,
    },
    Print(Expr),
    If {
        cond: Expr,
        then_branch: Vec<Stmt>,
        else_branch: Vec<Stmt>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    Input(String),
    FuncDef {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    Return(Expr),
    CallStmt {
        name: String,
        args: Vec<Expr>,
    },
}

pub fn parse(tokens: Vec<Token>) -> Result<Vec<Stmt>, String> {
    let mut parser = Parser { tokens, pos: 0 };
    parser.parse_program()
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn advance(&mut self) -> Option<Token> {
        if self.pos < self.tokens.len() {
            let tok = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(tok)
        } else {
            None
        }
    }

    fn expect(&mut self, expected: Token) -> Result<(), String> {
        match self.advance() {
            Some(tok) if tok == expected => Ok(()),
            Some(tok) => Err(format!("Diharapkan {:?}, tapi ketemu {:?}", expected, tok)),
            None => Err(format!(
                "Diharapkan {:?}, tapi kode berakhir terlalu cepat",
                expected
            )),
        }
    }

    fn parse_program(&mut self) -> Result<Vec<Stmt>, String> {
        let mut stmts = Vec::new();
        while self.peek().is_some() {
            stmts.push(self.parse_stmt()?);
        }
        Ok(stmts)
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect(Token::LBrace)?;
        let mut stmts = Vec::new();
        while let Some(tok) = self.peek() {
            if *tok == Token::RBrace {
                break;
            }
            stmts.push(self.parse_stmt()?);
        }
        self.expect(Token::RBrace)?;
        Ok(stmts)
    }

    fn parse_args(&mut self) -> Result<Vec<Expr>, String> {
        self.expect(Token::LParen)?;
        let mut args = Vec::new();
        if !matches!(self.peek(), Some(Token::RParen)) {
            loop {
                args.push(self.parse_expr()?);
                if matches!(self.peek(), Some(Token::Comma)) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect(Token::RParen)?;
        Ok(args)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, String> {
        match self.advance() {
            Some(Token::Number(0)) => {
                let name = match self.advance() {
                    Some(Token::Ident(n)) => n,
                    other => {
                        return Err(format!(
                            "Setelah opcode 0 harus nama variabel, ketemu {:?}",
                            other
                        ));
                    }
                };
                if matches!(self.peek(), Some(Token::LBracket)) {
                    let mut indices = Vec::new();
                    while matches!(self.peek(), Some(Token::LBracket)) {
                        self.advance();
                        indices.push(self.parse_expr()?);
                        self.expect(Token::RBracket)?;
                    }
                    self.expect(Token::Assign)?;
                    let value = self.parse_expr()?;
                    Ok(Stmt::IndexAssign {
                        name,
                        indices,
                        value,
                    })
                } else {
                    self.expect(Token::Assign)?;
                    let value = self.parse_expr()?;
                    Ok(Stmt::Assign { name, value })
                }
            }
            Some(Token::Number(1)) => {
                self.expect(Token::LParen)?;
                let expr = self.parse_expr()?;
                self.expect(Token::RParen)?;
                Ok(Stmt::Print(expr))
            }
            Some(Token::Number(2)) => {
                self.expect(Token::LParen)?;
                let cond = self.parse_expr()?;
                self.expect(Token::RParen)?;
                let then_branch = self.parse_block()?;
                let else_branch = if matches!(self.peek(), Some(Token::Number(3))) {
                    self.advance();
                    self.parse_block()?
                } else {
                    Vec::new()
                };
                Ok(Stmt::If {
                    cond,
                    then_branch,
                    else_branch,
                })
            }
            Some(Token::Number(3)) => Err(
                "Opcode 3 (else) hanya boleh muncul tepat setelah blok 2 (if)".to_string(),
            ),
            Some(Token::Number(4)) => {
                self.expect(Token::LParen)?;
                let cond = self.parse_expr()?;
                self.expect(Token::RParen)?;
                let body = self.parse_block()?;
                Ok(Stmt::While { cond, body })
            }
            Some(Token::Number(5)) => {
                let name = match self.advance() {
                    Some(Token::Ident(n)) => n,
                    other => {
                        return Err(format!(
                            "Setelah opcode 5 harus nama variabel, ketemu {:?}",
                            other
                        ));
                    }
                };
                Ok(Stmt::Input(name))
            }
            Some(Token::Number(6)) => {
                let name = match self.advance() {
                    Some(Token::Ident(n)) => n,
                    other => {
                        return Err(format!(
                            "Setelah opcode 6 harus nama fungsi, ketemu {:?}",
                            other
                        ));
                    }
                };
                self.expect(Token::LParen)?;
                let mut params = Vec::new();
                if !matches!(self.peek(), Some(Token::RParen)) {
                    loop {
                        match self.advance() {
                            Some(Token::Ident(p)) => params.push(p),
                            other => {
                                return Err(format!(
                                    "Parameter fungsi harus nama variabel, ketemu {:?}",
                                    other
                                ));
                            }
                        }
                        if matches!(self.peek(), Some(Token::Comma)) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                self.expect(Token::RParen)?;
                let body = self.parse_block()?;
                Ok(Stmt::FuncDef { name, params, body })
            }
            Some(Token::Number(7)) => {
                self.expect(Token::LParen)?;
                let expr = self.parse_expr()?;
                self.expect(Token::RParen)?;
                Ok(Stmt::Return(expr))
            }
            Some(Token::Number(8)) => {
                let name = match self.advance() {
                    Some(Token::Ident(n)) => n,
                    other => {
                        return Err(format!(
                            "Setelah opcode 8 harus nama fungsi, ketemu {:?}",
                            other
                        ));
                    }
                };
                let args = self.parse_args()?;
                Ok(Stmt::CallStmt { name, args })
            }
            Some(Token::Number(n)) => Err(format!("Opcode tidak dikenal: {}", n)),
            other => Err(format!(
                "Awal perintah harus berupa opcode angka, ketemu {:?}",
                other
            )),
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and()?;
        while matches!(self.peek(), Some(Token::Or)) {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: BinOp::Or,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_comparison()?;
        while matches!(self.peek(), Some(Token::And)) {
            self.advance();
            let right = self.parse_comparison()?;
            left = Expr::Binary {
                left: Box::new(left),
                op: BinOp::And,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_term()?;
        loop {
            let op = match self.peek() {
                Some(Token::Equal) => BinOp::Eq,
                Some(Token::NotEqual) => BinOp::NotEq,
                Some(Token::Less) => BinOp::Lt,
                Some(Token::LessEqual) => BinOp::LtEq,
                Some(Token::Greater) => BinOp::Gt,
                Some(Token::GreaterEqual) => BinOp::GtEq,
                _ => break,
            };
            self.advance();
            let right = self.parse_term()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_factor()?;
        loop {
            let op = match self.peek() {
                Some(Token::Plus) => BinOp::Add,
                Some(Token::Minus) => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_factor()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Some(Token::Star) => BinOp::Mul,
                Some(Token::Slash) => BinOp::Div,
                Some(Token::Percent) => BinOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::Binary {
                left: Box::new(left),
                op,
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        if matches!(self.peek(), Some(Token::Minus)) {
            self.advance();
            let expr = self.parse_unary()?;
            return Ok(Expr::UnaryMinus(Box::new(expr)));
        }
        if matches!(self.peek(), Some(Token::Bang)) {
            self.advance();
            let expr = self.parse_unary()?;
            return Ok(Expr::UnaryNot(Box::new(expr)));
        }
        self.parse_postfix()
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;
        while matches!(self.peek(), Some(Token::LBracket)) {
            self.advance();
            let index = self.parse_expr()?;
            self.expect(Token::RBracket)?;
            expr = Expr::Index {
                target: Box::new(expr),
                index: Box::new(index),
            };
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.advance() {
            Some(Token::Number(n)) => Ok(Expr::Number(n)),
            Some(Token::Float(f)) => Ok(Expr::Float(f)),
            Some(Token::StringLit(s)) => Ok(Expr::StringLit(s)),
            Some(Token::LBracket) => {
                let mut elements = Vec::new();
                if !matches!(self.peek(), Some(Token::RBracket)) {
                    loop {
                        elements.push(self.parse_expr()?);
                        if matches!(self.peek(), Some(Token::Comma)) {
                            self.advance();
                            if matches!(self.peek(), Some(Token::RBracket)) {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
                self.expect(Token::RBracket)?;
                Ok(Expr::Array(elements))
            }
            Some(Token::Ident(name)) => {
                if matches!(self.peek(), Some(Token::LParen)) {
                    let args = self.parse_args()?;
                    Ok(Expr::Call { name, args })
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Some(Token::LParen) => {
                let expr = self.parse_expr()?;
                self.expect(Token::RParen)?;
                Ok(expr)
            }
            other => Err(format!("Ekspresi tidak valid, ketemu {:?}", other)),
        }
    }
}