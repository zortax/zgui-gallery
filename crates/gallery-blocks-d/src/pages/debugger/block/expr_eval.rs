use std::cmp::Ordering;

use super::expr_parse::{Node, parse};
use super::trace::Var;
use super::value::{Typed, Value};

/// What an expression can see: the locals of one frame, then the statics.
pub struct Scope<'a> {
    pub locals: &'a [Var],
    pub statics: &'a [Var],
}

/// Parses and evaluates `src`. The error is what a watch shows in place of a value.
pub fn evaluate(src: &str, scope: &Scope<'_>) -> Result<Typed, String> {
    eval(&parse(src)?, scope)
}

/// Whether a breakpoint condition holds.
pub fn holds(src: &str, scope: &Scope<'_>) -> Result<bool, String> {
    match evaluate(src, scope)?.value {
        Value::Bool(b) => Ok(b),
        _ => Err("a condition must be a `bool`".into()),
    }
}

fn eval(node: &Node, scope: &Scope<'_>) -> Result<Typed, String> {
    match node {
        Node::Int(n) => Ok(Typed::int("i64", *n)),
        Node::Char(c) => Ok(Typed::char(*c)),
        Node::Str(s) => Ok(Typed::str("&str", s)),
        Node::Bool(b) => Ok(Typed::bool(*b)),
        Node::Name(name) => name_of(name, scope),
        Node::Field(base, field) => {
            let base = eval(base, scope)?;
            match &base.value {
                Value::Record { fields, .. } => fields
                    .iter()
                    .find(|(label, _)| label.as_ref() == field)
                    .map(|(_, v)| v.clone())
                    .ok_or_else(|| format!("no field `{field}` on type `{}`", base.ty)),
                _ => Err(format!("no field `{field}` on type `{}`", base.ty)),
            }
        }
        Node::Method(base, method) => call(eval(base, scope)?, method),
        Node::Index(base, at) => index(eval(base, scope)?, eval(at, scope)?),
        Node::Neg(inner) => match eval(inner, scope)?.value {
            Value::Int(n) => n
                .checked_neg()
                .map(|n| Typed::int("i64", n))
                .ok_or_else(|| "attempt to negate with overflow".into()),
            _ => Err("cannot apply unary operator `-`".into()),
        },
        Node::Not(inner) => match eval(inner, scope)?.value {
            Value::Bool(b) => Ok(Typed::bool(!b)),
            _ => Err("cannot apply unary operator `!`".into()),
        },
        Node::Binary(lhs, op, rhs) => binary(eval(lhs, scope)?, op, eval(rhs, scope)?),
    }
}

/// A local by its name; a static by its path or its last segment.
fn name_of(name: &str, scope: &Scope<'_>) -> Result<Typed, String> {
    let local = scope.locals.iter().rev().find(|v| v.name.as_ref() == name);
    let r#static = || {
        scope
            .statics
            .iter()
            .find(|v| v.name.as_ref() == name || v.name.rsplit("::").next() == Some(name))
    };
    local
        .or_else(r#static)
        .map(|v| v.value.clone())
        .ok_or_else(|| format!("cannot find value `{name}` in this scope"))
}

fn call(base: Typed, method: &str) -> Result<Typed, String> {
    let len = match &base.value {
        Value::Seq(items) => Some(items.len()),
        Value::Map(entries) => Some(entries.len()),
        Value::Str(s) => Some(s.len()),
        _ => None,
    };
    match (method, len, &base.value) {
        ("len", Some(n), _) => Ok(Typed::int("usize", n as i64)),
        ("is_empty", Some(n), _) => Ok(Typed::bool(n == 0)),
        ("clone" | "to_owned", ..) => Ok(base),
        ("unwrap", _, Value::Record { name, fields, .. }) if name.as_ref() == "Some" => fields
            .first()
            .map(|(_, v)| v.clone())
            .ok_or_else(|| "called `Option::unwrap()` on a `None` value".into()),
        ("unwrap", _, Value::Unit(name)) if name.as_ref() == "None" => {
            Err("called `Option::unwrap()` on a `None` value".into())
        }
        _ => Err(format!(
            "no method named `{method}` found for `{}`",
            base.ty
        )),
    }
}

fn index(base: Typed, at: Typed) -> Result<Typed, String> {
    match (&base.value, &at.value) {
        (Value::Seq(items), Value::Int(i)) => {
            let found = usize::try_from(*i).ok().and_then(|i| items.get(i));
            found.cloned().ok_or_else(|| {
                format!(
                    "index out of bounds: the len is {} but the index is {i}",
                    items.len()
                )
            })
        }
        (Value::Map(entries), Value::Str(key)) => entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
            .ok_or_else(|| format!("no entry for key {key:?}")),
        _ => Err(format!(
            "the type `{}` cannot be indexed by `{}`",
            base.ty, at.ty
        )),
    }
}

fn binary(lhs: Typed, op: &str, rhs: Typed) -> Result<Typed, String> {
    match op {
        "&&" | "||" => match (&lhs.value, &rhs.value) {
            (Value::Bool(a), Value::Bool(b)) => {
                Ok(Typed::bool(if op == "&&" { *a && *b } else { *a || *b }))
            }
            _ => Err(format!(
                "mismatched types: expected `bool`, found `{}`",
                if matches!(lhs.value, Value::Bool(_)) {
                    &rhs.ty
                } else {
                    &lhs.ty
                }
            )),
        },
        "==" | "!=" | "<" | "<=" | ">" | ">=" => compare(&lhs, op, &rhs),
        _ => arithmetic(lhs, op, rhs),
    }
}

fn compare(lhs: &Typed, op: &str, rhs: &Typed) -> Result<Typed, String> {
    let order = match (&lhs.value, &rhs.value) {
        (Value::Int(a), Value::Int(b)) => a.cmp(b),
        (Value::Char(a), Value::Char(b)) => a.cmp(b),
        (Value::Str(a), Value::Str(b)) => a.cmp(b),
        (Value::Bool(a), Value::Bool(b)) => a.cmp(b),
        (a, b) if op == "==" || op == "!=" => {
            let same = std::mem::discriminant(a) == std::mem::discriminant(b);
            if !same {
                return Err(format!(
                    "mismatched types: expected `{}`, found `{}`",
                    lhs.ty, rhs.ty
                ));
            }
            if lhs.summary() == rhs.summary() {
                Ordering::Equal
            } else {
                Ordering::Less
            }
        }
        _ => {
            return Err(format!(
                "binary operation `{op}` cannot be applied to `{}`",
                lhs.ty
            ));
        }
    };
    let yes = match op {
        "==" => order.is_eq(),
        "!=" => order.is_ne(),
        "<" => order.is_lt(),
        "<=" => order.is_le(),
        ">" => order.is_gt(),
        _ => order.is_ge(),
    };
    Ok(Typed::bool(yes))
}

fn arithmetic(lhs: Typed, op: &str, rhs: Typed) -> Result<Typed, String> {
    let (Value::Int(a), Value::Int(b)) = (&lhs.value, &rhs.value) else {
        let (l, r) = (&lhs.ty, &rhs.ty);
        return Err(match op {
            "+" => format!("cannot add `{r}` to `{l}`"),
            "-" => format!("cannot subtract `{r}` from `{l}`"),
            "*" => format!("cannot multiply `{l}` by `{r}`"),
            "/" => format!("cannot divide `{l}` by `{r}`"),
            _ => format!("cannot calculate the remainder of `{l}` divided by `{r}`"),
        });
    };
    let verb = match op {
        "+" => "add",
        "-" => "subtract",
        "*" => "multiply",
        "/" => "divide",
        _ => "calculate the remainder",
    };
    let value = match op {
        "+" => a.checked_add(*b),
        "-" => a.checked_sub(*b),
        "*" => a.checked_mul(*b),
        "/" if *b == 0 => return Err("attempt to divide by zero".into()),
        "/" => a.checked_div(*b),
        _ if *b == 0 => {
            return Err("attempt to calculate the remainder with a divisor of zero".into());
        }
        _ => a.checked_rem(*b),
    };
    let ty = lhs.ty.trim_start_matches('&').to_owned();
    value
        .filter(|n| fits(&ty, *n))
        .map(|n| Typed::int(&ty, n))
        .ok_or_else(|| format!("attempt to {verb} with overflow"))
}

/// Whether `n` is a value of the integer type `ty`: the unsigned ones have no negatives.
fn fits(ty: &str, n: i64) -> bool {
    match ty {
        "usize" | "u64" => n >= 0,
        "u32" => u32::try_from(n).is_ok(),
        _ => true,
    }
}
