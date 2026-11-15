use super::machine::Slot;
use super::trace::Var;
use super::value::Typed;

/// A token of `calc`'s lexer, as the trace plays it.
#[derive(Clone, PartialEq, Debug)]
pub enum Tok {
    Num(i64),
    Ident(String),
    Op(char),
    LParen,
    RParen,
}

/// A node of `calc`'s expression tree.
#[derive(Clone, PartialEq, Debug)]
pub enum Ex {
    Num(i64),
    Var(String),
    Binary {
        op: char,
        lhs: Box<Ex>,
        rhs: Box<Ex>,
    },
}

impl Tok {
    pub fn typed(&self) -> Typed {
        const TY: &str = "Token";
        match self {
            Tok::Num(n) => Typed::tuple(TY, "Num", vec![Typed::int("i64", *n)]),
            Tok::Ident(s) => Typed::tuple(TY, "Ident", vec![Typed::str("String", s)]),
            Tok::Op(c) => Typed::tuple(TY, "Op", vec![Typed::char(*c)]),
            Tok::LParen => Typed::unit(TY, "LParen"),
            Tok::RParen => Typed::unit(TY, "RParen"),
        }
    }
}

impl Ex {
    pub fn typed(&self, ty: &str) -> Typed {
        match self {
            Ex::Num(n) => Typed::tuple(ty, "Num", vec![Typed::int("i64", *n)]),
            Ex::Var(s) => Typed::tuple(ty, "Var", vec![Typed::str("String", s)]),
            Ex::Binary { op, lhs, rhs } => Typed::record(
                ty,
                "Binary",
                vec![
                    ("op", Typed::char(*op)),
                    ("lhs", lhs.typed("Box<Expr>")),
                    ("rhs", rhs.typed("Box<Expr>")),
                ],
            ),
        }
    }
}

pub fn tokens_typed(ty: &str, tokens: &[Tok]) -> Typed {
    Typed::seq(ty, tokens.iter().map(Tok::typed).collect())
}

pub fn option_token(token: Option<&Tok>, ty: &str) -> Typed {
    match token {
        Some(t) => Typed::tuple(ty, "Some", vec![t.typed()]),
        None => Typed::unit(ty, "None"),
    }
}

/// What lives longer than any one frame: the environment `main` owns, the parser `parse` owns,
/// and the statics.
#[derive(Default)]
pub struct World {
    pub vars: Vec<(String, i64)>,
    pub lookups: u32,
    pub tokens: Vec<Tok>,
    pub pos: usize,
    pub evals: u32,
}

impl World {
    pub fn env(&self, ty: &str) -> Typed {
        let vars = self
            .vars
            .iter()
            .map(|(k, v)| (k.clone(), Typed::int("i64", *v)))
            .collect();
        Typed::record(
            ty,
            "Env",
            vec![
                ("vars", Typed::map("HashMap<String, i64>", vars)),
                ("lookups", Typed::int("u32", i64::from(self.lookups))),
            ],
        )
    }

    pub fn parser(&self, ty: &str) -> Typed {
        Typed::record(
            ty,
            "Parser",
            vec![
                ("tokens", tokens_typed("&[Token]", &self.tokens)),
                ("pos", Typed::int("usize", self.pos as i64)),
            ],
        )
    }

    pub fn resolve(&self, slot: &Slot) -> Typed {
        match slot {
            Slot::Own(value) => value.clone(),
            Slot::Env(ty) => self.env(ty),
            Slot::Parser(ty) => self.parser(ty),
        }
    }

    pub fn statics(&self) -> Vec<Var> {
        vec![
            Var {
                name: "calc::VERSION".into(),
                value: Typed::str("&str", "0.3.1"),
                line: None,
            },
            Var {
                name: "calc::eval::EVALS".into(),
                value: Typed::int("AtomicU32", i64::from(self.evals)),
                line: None,
            },
        ]
    }

    pub fn lookup(&self, name: &str) -> i64 {
        self.vars
            .iter()
            .find(|(k, _)| k == name)
            .map_or(0, |(_, v)| *v)
    }
}
