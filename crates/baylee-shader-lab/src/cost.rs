//! How much work a fragment asks for, counted in the composed shader instead
//! of timed: the same number on every machine, so a test can hold it.
//!
//! The count is of scalar operations along the **dearest path**: of two
//! branches the dearer one, a loop times its rounds, a function where it is
//! called. A square root counts for a few additions, a texture read for a
//! handful ([`weight`]); the weights are the usual relative throughputs, not
//! any one card's. What a compiler works out while it compiles counts
//! nothing, and what is the same for every pixel of a draw is told apart
//! ([`Cost::steady`]): it is work a uniform could carry.
//!
//! It ranks and it guards. It does not predict milliseconds: `shader-lab
//! time` does that.

use std::collections::HashMap;

use naga::proc::TypeResolution;
use naga::valid::FunctionInfo;
use naga::{
    BinaryOperator, Block, Expression, Function, Handle, Literal, MathFunction, Module, Statement,
    TypeInner, UnaryOperator,
};

/// How often a value can change: never once compiled, never within a draw,
/// from pixel to pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Rate {
    #[default]
    Constant,
    Draw,
    Pixel,
}

/// Work, in scalar operations.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cost {
    /// Everything, along the dearest path.
    pub work: f64,
    /// The part of it that is the same for every pixel of one draw.
    pub steady: f64,
    /// Texture reads along that path.
    pub reads: f64,
}

impl Cost {
    fn then(self, next: Self) -> Self {
        Self {
            work: self.work + next.work,
            steady: self.steady + next.steady,
            reads: self.reads + next.reads,
        }
    }

    fn times(self, rounds: f64) -> Self {
        Self {
            work: self.work * rounds,
            steady: self.steady * rounds,
            reads: self.reads * rounds,
        }
    }

    fn dearer(self, other: Self) -> Self {
        if other.work > self.work { other } else { self }
    }
}

/// What a loop is taken to run where its bound is not written in it.
const UNKNOWN_ROUNDS: f64 = 8.0;

/// The cost of the module's fragment stage, the dearest one where a file
/// holds several.
///
/// # Panics
/// If the module has no fragment stage or does not validate: it came out of
/// [`crate::compose`], which checked it.
#[must_use]
pub fn of_fragment(module: &Module) -> Cost {
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(module)
    .expect("validated when it was composed");
    let mut counter = Counter {
        module,
        info: &info,
        seen: HashMap::new(),
    };
    module
        .entry_points
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.stage == naga::ShaderStage::Fragment)
        .map(|(at, entry)| {
            let rates = vec![Rate::Pixel; entry.function.arguments.len()];
            let entered = counter.function(&entry.function, info.get_entry_point(at), &rates);
            entered.cost
        })
        .reduce(Cost::dearer)
        .expect("a fragment stage")
}

#[derive(Clone, Copy, Debug)]
struct Called {
    cost: Cost,
    result: Rate,
}

struct Counter<'a> {
    module: &'a Module,
    info: &'a naga::valid::ModuleInfo,
    seen: HashMap<(Handle<Function>, Vec<Rate>), Called>,
}

/// What is known of one function called one way.
struct Frame<'a> {
    function: &'a Function,
    info: &'a FunctionInfo,
    arguments: &'a [Rate],
    /// By expression, and by local variable.
    rates: Vec<Rate>,
    locals: Vec<Rate>,
    result: Rate,
}

impl<'a> Counter<'a> {
    fn call(&mut self, function: Handle<Function>, arguments: Vec<Rate>) -> Called {
        if let Some(known) = self.seen.get(&(function, arguments.clone())) {
            return *known;
        }
        let module: &'a Module = self.module;
        let info: &'a naga::valid::ModuleInfo = self.info;
        let found = self.function(&module.functions[function], &info[function], &arguments);
        self.seen.insert((function, arguments), found);
        found
    }

    fn function(&mut self, function: &Function, info: &FunctionInfo, arguments: &[Rate]) -> Called {
        let mut frame = Frame {
            function,
            info,
            arguments,
            rates: vec![Rate::Constant; function.expressions.len()],
            locals: vec![Rate::Constant; function.local_variables.len()],
            result: Rate::Constant,
        };
        // A variable is as changeable as anything ever stored in it, and a
        // store under a condition as the condition: read again until nothing
        // moves, which is at most once per rate and variable in practice.
        loop {
            let before = (frame.locals.clone(), frame.rates.clone());
            self.rate_block(&mut frame, &function.body, Rate::Constant);
            if before == (frame.locals.clone(), frame.rates.clone()) {
                break;
            }
        }
        let cost = self.block(&mut frame, &function.body).0;
        Called {
            cost,
            result: frame.result,
        }
    }

    fn rate_of(&self, frame: &Frame, at: Handle<Expression>) -> Rate {
        let of = |other: Handle<Expression>| frame.rates[other.index()];
        let some = |other: Option<Handle<Expression>>| other.map_or(Rate::Constant, of);
        match &frame.function.expressions[at] {
            Expression::Literal(_)
            | Expression::Constant(_)
            | Expression::Override(_)
            | Expression::ZeroValue(_) => Rate::Constant,
            Expression::GlobalVariable(global) => match self.module.global_variables[*global].space
            {
                naga::AddressSpace::Private => Rate::Pixel,
                _ => Rate::Draw,
            },
            Expression::Compose { components, .. } => {
                components.iter().map(|c| of(*c)).max().unwrap_or_default()
            }
            Expression::Access { base, index } => of(*base).max(of(*index)),
            Expression::AccessIndex { base, .. } => of(*base),
            Expression::Splat { value, .. } => of(*value),
            Expression::Swizzle { vector, .. } => of(*vector),
            Expression::FunctionArgument(number) => frame.arguments[*number as usize],
            Expression::LocalVariable(local) => frame.locals[local.index()],
            Expression::Load { pointer } => of(*pointer),
            Expression::ImageLoad { coordinate, .. } => of(*coordinate).max(Rate::Draw),
            Expression::ImageQuery { .. } => Rate::Draw,
            Expression::Unary { expr, .. } | Expression::As { expr, .. } => of(*expr),
            Expression::Binary { left, right, .. } => of(*left).max(of(*right)),
            Expression::Select {
                condition,
                accept,
                reject,
            } => of(*condition).max(of(*accept)).max(of(*reject)),
            Expression::Relational { argument, .. } => of(*argument),
            Expression::Math {
                arg,
                arg1,
                arg2,
                arg3,
                ..
            } => of(*arg).max(some(*arg1)).max(some(*arg2)).max(some(*arg3)),
            // Set where the call stands.
            Expression::CallResult(_) => of(at),
            _ => Rate::Pixel,
        }
    }

    /// The variable a pointer leads to, if it is one of this function's.
    fn local_below(function: &Function, mut at: Handle<Expression>) -> Option<usize> {
        loop {
            match &function.expressions[at] {
                Expression::Access { base, .. } | Expression::AccessIndex { base, .. } => {
                    at = *base;
                }
                Expression::LocalVariable(local) => return Some(local.index()),
                _ => return None,
            }
        }
    }

    fn rate_block(&mut self, frame: &mut Frame, block: &Block, under: Rate) {
        for (at, _) in frame.function.expressions.iter() {
            frame.rates[at.index()] = self.rate_of(frame, at);
        }
        for statement in block {
            match statement {
                Statement::Emit(range) => {
                    for at in range.clone() {
                        frame.rates[at.index()] = self.rate_of(frame, at);
                    }
                }
                Statement::Block(inner) => self.rate_block(frame, inner, under),
                Statement::If {
                    condition,
                    accept,
                    reject,
                } => {
                    let under = under.max(frame.rates[condition.index()]);
                    self.rate_block(frame, accept, under);
                    self.rate_block(frame, reject, under);
                }
                Statement::Switch { selector, cases } => {
                    let under = under.max(frame.rates[selector.index()]);
                    for case in cases {
                        self.rate_block(frame, &case.body, under);
                    }
                }
                Statement::Loop {
                    body, continuing, ..
                } => {
                    self.rate_block(frame, body, under);
                    self.rate_block(frame, continuing, under);
                }
                Statement::Return { value } => {
                    let value = value.map_or(Rate::Constant, |at| frame.rates[at.index()]);
                    frame.result = frame.result.max(under).max(value);
                }
                Statement::Store { pointer, value } => {
                    if let Some(local) = Self::local_below(frame.function, *pointer) {
                        let rate = under.max(frame.rates[value.index()]);
                        frame.locals[local] = frame.locals[local].max(rate);
                    }
                }
                Statement::Call {
                    function,
                    arguments,
                    result,
                } => {
                    let rates = arguments.iter().map(|at| frame.rates[at.index()]);
                    let called = self.call(*function, rates.collect());
                    if let Some(result) = result {
                        frame.rates[result.index()] = called.result;
                    }
                }
                _ => {}
            }
        }
    }

    /// The dearest way through `block`, and whether that way leaves the
    /// function.
    fn block(&mut self, frame: &mut Frame, block: &[Statement]) -> (Cost, bool) {
        let mut so_far = Cost::default();
        for (number, statement) in block.iter().enumerate() {
            match statement {
                Statement::Emit(range) => {
                    for at in range.clone() {
                        so_far = so_far.then(self.expression(frame, at));
                    }
                }
                Statement::Block(inner) => {
                    let (cost, left) = self.block(frame, inner);
                    so_far = so_far.then(cost);
                    if left {
                        return (so_far, true);
                    }
                }
                // What this pipeline can never come to costs it nothing.
                Statement::If {
                    condition,
                    accept,
                    reject,
                } if settled(self.module, frame.function, &block[..number], *condition)
                    .is_some() =>
                {
                    let taken = settled(self.module, frame.function, &block[..number], *condition)
                        == Some(true);
                    let (cost, left) = self.block(frame, if taken { accept } else { reject });
                    so_far = so_far.then(cost);
                    if left {
                        return (so_far, true);
                    }
                }
                Statement::If { accept, reject, .. } => {
                    let (yes, yes_left) = self.block(frame, accept);
                    let (no, no_left) = self.block(frame, reject);
                    if yes_left == no_left {
                        so_far = so_far.then(yes.dearer(no));
                        if yes_left {
                            return (so_far, true);
                        }
                    } else {
                        let (gone, stays) = if yes_left { (yes, no) } else { (no, yes) };
                        let (rest, left) = self.block(frame, &block[number + 1..]);
                        let onward = stays.then(rest);
                        let leaves = gone.work >= onward.work || left;
                        return (so_far.then(gone.dearer(onward)), leaves);
                    }
                }
                Statement::Switch { cases, .. } => {
                    let dearest = cases
                        .iter()
                        .map(|case| self.block(frame, &case.body).0)
                        .fold(Cost::default(), Cost::dearer);
                    so_far = so_far.then(dearest);
                }
                Statement::Loop {
                    body, continuing, ..
                } => {
                    let rounds =
                        rounds(self.module, frame.function, block, number, body, continuing);
                    let one = self
                        .block(frame, body)
                        .0
                        .then(self.block(frame, continuing).0);
                    so_far = so_far.then(one.times(rounds));
                }
                Statement::Call {
                    function,
                    arguments,
                    ..
                } => {
                    let rates = arguments.iter().map(|at| frame.rates[at.index()]);
                    let called = self.call(*function, rates.collect());
                    so_far = so_far.then(called.cost);
                }
                Statement::Return { .. } | Statement::Kill => return (so_far, true),
                Statement::Break | Statement::Continue => return (so_far, false),
                _ => {}
            }
        }
        (so_far, false)
    }

    fn expression(&self, frame: &Frame, at: Handle<Expression>) -> Cost {
        let rate = frame.rates[at.index()];
        if rate == Rate::Constant {
            return Cost::default();
        }
        let width = |of: Handle<Expression>| -> f64 {
            let inner = match &frame.info[of].ty {
                TypeResolution::Handle(ty) => &self.module.types[*ty].inner,
                TypeResolution::Value(inner) => inner,
            };
            match inner {
                TypeInner::Vector { size, .. } => f64::from(*size as u8),
                TypeInner::Matrix { columns, rows, .. } => {
                    f64::from(*columns as u8) * f64::from(*rows as u8)
                }
                _ => 1.0,
            }
        };
        let (work, reads) = weight(&frame.function.expressions[at], width(at), &width);
        Cost {
            work,
            steady: if rate == Rate::Draw { work } else { 0.0 },
            reads,
        }
    }
}

/// What one expression costs, `lanes` wide, and how many textures it reads.
fn weight(
    expression: &Expression,
    lanes: f64,
    width: &dyn Fn(Handle<Expression>) -> f64,
) -> (f64, f64) {
    let work = match expression {
        Expression::ImageSample { .. } => return (12.0, 1.0),
        Expression::ImageLoad { .. } => return (8.0, 1.0),
        Expression::Binary { op, left, right } => {
            let (left, right) = (width(*left), width(*right));
            match op {
                // A matrix times a vector, or the other way round.
                BinaryOperator::Multiply if left > 4.0 || right > 4.0 => left.max(right) * 2.0,
                BinaryOperator::Divide => 3.0 * lanes,
                BinaryOperator::Modulo => 6.0 * lanes,
                _ => lanes,
            }
        }
        Expression::Unary { .. }
        | Expression::As { .. }
        | Expression::Select { .. }
        | Expression::Relational { .. } => lanes,
        Expression::Derivative { .. } => 2.0 * lanes,
        Expression::Math { fun, arg, .. } => {
            let wide = width(*arg);
            match fun {
                MathFunction::Mix | MathFunction::Fract | MathFunction::Clamp => 2.0 * lanes,
                MathFunction::SmoothStep => 8.0 * lanes,
                MathFunction::Sqrt | MathFunction::InverseSqrt => 4.0 * lanes,
                MathFunction::Sin | MathFunction::Cos => 6.0 * lanes,
                MathFunction::Exp | MathFunction::Exp2 | MathFunction::Log | MathFunction::Log2 => {
                    5.0 * lanes
                }
                MathFunction::Pow => 9.0 * lanes,
                MathFunction::Tan
                | MathFunction::Asin
                | MathFunction::Acos
                | MathFunction::Atan => 14.0 * lanes,
                MathFunction::Atan2 => 20.0 * lanes,
                MathFunction::Dot => 2.0 * wide - 1.0,
                MathFunction::Cross => 9.0,
                MathFunction::Length => 2.0 * wide + 3.0,
                MathFunction::Distance | MathFunction::Normalize => 3.0 * wide + 3.0,
                _ => lanes,
            }
        }
        // Names, reads out of registers and uniforms, and putting a vector
        // together are no work of their own.
        _ => 0.0,
    };
    (work, 0.0)
}

fn number(module: &Module, function: &Function, at: Handle<Expression>) -> Option<f64> {
    let literal = match &function.expressions[at] {
        Expression::Literal(literal) => literal,
        Expression::Constant(constant) => {
            let init = module.constants[*constant].init;
            let Expression::Literal(literal) = &module.global_expressions[init] else {
                return None;
            };
            literal
        }
        Expression::ZeroValue(_) => return Some(0.0),
        _ => return None,
    };
    match *literal {
        Literal::F32(value) => Some(f64::from(value)),
        Literal::I32(value) => Some(f64::from(value)),
        Literal::U32(value) => Some(f64::from(value)),
        _ => None,
    }
}

/// The answer to a question the pipeline's own constants have answered
/// already: a dressing this one does not draw. `before` is the block up to
/// where it is asked.
fn settled(
    module: &Module,
    function: &Function,
    before: &[Statement],
    at: Handle<Expression>,
) -> Option<bool> {
    let settled = |at| settled(module, function, before, at);
    match function.expressions[at] {
        Expression::Literal(Literal::Bool(answer)) => Some(answer),
        Expression::Constant(constant) => {
            let init = module.constants[constant].init;
            match module.global_expressions[init] {
                Expression::Literal(Literal::Bool(answer)) => Some(answer),
                _ => None,
            }
        }
        Expression::Unary {
            op: UnaryOperator::LogicalNot,
            expr,
        } => settled(expr).map(|answer| !answer),
        Expression::Binary {
            op: op @ (BinaryOperator::Equal | BinaryOperator::NotEqual),
            left,
            right,
        } => {
            let left = number(module, function, left)?;
            let same = (left - number(module, function, right)?).abs() < f64::EPSILON;
            Some(same == (op == BinaryOperator::Equal))
        }
        // `a && b` and `a || b` reach the module as a nameless variable that
        // an `if` on `a` sets, to `b` or to what `a` alone decides.
        Expression::Load { pointer } => {
            let Expression::LocalVariable(answer) = function.expressions[pointer] else {
                return None;
            };
            if function.local_variables[answer].name.is_some() {
                return None;
            }
            before.iter().rev().find_map(|statement| {
                let Statement::If {
                    condition,
                    accept,
                    reject,
                } = statement
                else {
                    return None;
                };
                let written = |block: &Block| match block.last() {
                    Some(Statement::Store { pointer, value })
                        if matches!(function.expressions[*pointer],
                            Expression::LocalVariable(to) if to == answer) =>
                    {
                        Some(*value)
                    }
                    _ => None,
                };
                let (yes, no) = (written(accept)?, written(reject)?);
                match settled(*condition) {
                    Some(true) => settled(yes),
                    Some(false) => settled(no),
                    None => settled(yes).filter(|answer| settled(no) == Some(*answer)),
                }
            })
        }
        _ => None,
    }
}

/// How often a counting loop runs, out of `var i = a; i < b; i += c`.
fn rounds(
    module: &Module,
    function: &Function,
    around: &[Statement],
    number_of_loop: usize,
    body: &Block,
    continuing: &Block,
) -> f64 {
    let bound = body.iter().find_map(|statement| {
        let Statement::If { condition, .. } = statement else {
            return None;
        };
        let Expression::Binary { op, left, right } = &function.expressions[*condition] else {
            return None;
        };
        let Expression::Load { pointer } = &function.expressions[*left] else {
            return None;
        };
        let to = number(module, function, *right)?;
        let to = match op {
            BinaryOperator::LessEqual | BinaryOperator::GreaterEqual => to + 1.0,
            BinaryOperator::Less | BinaryOperator::Greater => to,
            _ => return None,
        };
        Some((Counter::local_below(function, *pointer)?, to))
    });
    let Some((counter, to)) = bound else {
        return UNKNOWN_ROUNDS;
    };
    let stored = |block: &[Statement]| {
        block.iter().rev().find_map(|statement| match statement {
            Statement::Store { pointer, value }
                if Counter::local_below(function, *pointer) == Some(counter) =>
            {
                Some(*value)
            }
            _ => None,
        })
    };
    let from = stored(&around[..number_of_loop])
        .and_then(|value| number(module, function, value))
        .or_else(|| {
            function
                .local_variables
                .iter()
                .nth(counter)
                .and_then(|(_, local)| local.init)
                .and_then(|init| number(module, function, init))
        })
        .unwrap_or(0.0);
    let step = stored(continuing)
        .and_then(|value| match &function.expressions[value] {
            Expression::Binary { right, .. } => number(module, function, *right),
            _ => None,
        })
        .unwrap_or(1.0);
    ((to - from) / step).abs().ceil().max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn work(source: &str) -> f64 {
        let module = naga::front::wgsl::parse_str(source).expect("a shader");
        of_fragment(&module).work
    }

    /// A branch the pipeline's constants close costs nothing, on either side
    /// of it, and one that a uniform decides costs its dearer side.
    #[test]
    fn a_branch_this_pipeline_never_takes_is_free() {
        let shader = |theme: &str, asked: &str| {
            format!(
                "@group(0) @binding(0) var<uniform> live: u32;
                const THEME: u32 = {theme};
                @fragment fn fragment(@location(0) x: f32) -> @location(0) vec4<f32> {{
                    if ({asked}) {{ return vec4<f32>(sin(cos(tan(x)))); }}
                    return vec4<f32>(x);
                }}"
            )
        };
        // An `&&` costs the store of its answer and no more.
        for asked in [
            "THEME == 1u",
            "THEME == 1u && x > 0.0",
            "x > 0.0 && THEME == 1u",
        ] {
            assert!(work(&shader("2u", asked)) < 3.0, "{asked}");
            assert!(work(&shader("1u", asked)) > 6.0, "{asked}");
        }
        assert!(work(&shader("2u", "THEME != 1u || x > 0.0")) > 6.0);
        assert!(work(&shader("2u", "live == 1u")) > 6.0);
    }
}
