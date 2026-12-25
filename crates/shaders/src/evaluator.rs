//! Runs a function of the common form on the CPU, for tests: what a program this crate makes gives,
//! worked out from naga's description of its statements and expressions, without a device. A pixel is
//! run with the one to its right and the one below it (its lanes), so a derivative is their
//! difference; control flow, indices and addresses follow the pixel itself. An expression read before
//! the statement that emits it, operands of different kinds and an index out of bounds fail the test.

extern crate std;

use alloc::boxed::Box;
use alloc::vec::Vec;
use naga::{
    ArraySize, AtomicFunction, BinaryOperator, Block, DerivativeAxis, Expression, FastHashMap,
    Function, GlobalVariable, Handle, ImageQuery, Literal, LocalVariable, MathFunction, Module,
    RelationalFunction, SampleLevel, ScalarKind, Statement, SwitchValue, SwizzleComponent, Type,
    TypeInner, UnaryOperator,
};

/// The pixel, the one to its right and the one below it.
pub(crate) const LANES: usize = 3;

/// The bytes of four words.
const SLOT: u32 = 16;

/// The statements a program may run, past which it is taken not to end.
const STEPS: usize = 2_000_000;

/// Where a pointer starts: a global variable, or a local one of the call at a depth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Root {
    Global(Handle<GlobalVariable>),
    Local(usize, Handle<LocalVariable>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    /// The bits of a scalar in each lane; a boolean's are 0 or 1.
    Scalar(ScalarKind, [u32; LANES]),
    /// The components, elements or members of a vector, array or struct.
    Parts(Vec<Value>),
    Pointer(Root, Vec<usize>),
    /// A texture or sampler.
    Resource(Handle<GlobalVariable>),
}

pub(crate) fn u(v: u32) -> Value {
    Value::Scalar(ScalarKind::Uint, [v; LANES])
}

pub(crate) fn i(v: i32) -> Value {
    Value::Scalar(ScalarKind::Sint, [v.cast_unsigned(); LANES])
}

pub(crate) fn f(v: f32) -> Value {
    slope([v; LANES])
}

pub(crate) fn b(v: bool) -> Value {
    Value::Scalar(ScalarKind::Bool, [v.into(); LANES])
}

/// A float that differs between the pixel, the one to its right and the one below it.
pub(crate) fn slope(lanes: [f32; LANES]) -> Value {
    Value::Scalar(ScalarKind::Float, lanes.map(f32::to_bits))
}

/// A vector, array or struct of `of(v)` for each of `values`.
pub(crate) fn parts<T: Copy>(of: impl Fn(T) -> Value, values: &[T]) -> Value {
    Value::Parts(values.iter().map(|&v| of(v)).collect())
}

impl Value {
    /// The pixel's own bits of a scalar.
    pub(crate) fn bits(&self) -> u32 {
        match self {
            Value::Scalar(_, lanes) => lanes[0],
            other => panic!("{other:?} is no scalar"),
        }
    }

    /// The parts of a vector, array or struct.
    pub(crate) fn list(&self) -> &[Value] {
        match self {
            Value::Parts(parts) => parts,
            other => panic!("{other:?} has no parts"),
        }
    }

    /// The pixel's own bits of every scalar in it, in order.
    pub(crate) fn words(&self) -> Vec<u32> {
        match self {
            Value::Scalar(..) => alloc::vec![self.bits()],
            _ => self.list().iter().flat_map(Value::words).collect(),
        }
    }

    /// The pixel's own floats, in order.
    pub(crate) fn floats(&self) -> Vec<f32> {
        self.words().into_iter().map(f32::from_bits).collect()
    }

    /// `of` done to every scalar.
    fn each(&self, of: &impl Fn(ScalarKind, [u32; LANES]) -> Value) -> Value {
        match self {
            Value::Scalar(kind, lanes) => of(*kind, *lanes),
            _ => Value::Parts(self.list().iter().map(|v| v.each(of)).collect()),
        }
    }
}

/// `of` done to the scalars of `left` and `right`, component by component; a scalar beside a vector is
/// taken for each component.
fn paired(
    left: &Value,
    right: &Value,
    of: &impl Fn((ScalarKind, [u32; LANES]), (ScalarKind, [u32; LANES])) -> Value,
) -> Value {
    match (left, right) {
        (&Value::Scalar(k, x), &Value::Scalar(l, y)) => of((k, x), (l, y)),
        (Value::Parts(x), Value::Parts(y)) => {
            assert_eq!(x.len(), y.len(), "vectors of two sizes");
            Value::Parts(x.iter().zip(y).map(|(x, y)| paired(x, y, of)).collect())
        }
        (Value::Parts(x), y) => Value::Parts(x.iter().map(|x| paired(x, y, of)).collect()),
        (x, y) => Value::Parts(y.list().iter().map(|y| paired(x, y, of)).collect()),
    }
}

/// The level a sample names.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Level {
    Auto,
    Zero,
    Exact(Value),
    Bias(Value),
    Gradient(Value, Value),
}

/// One operation on a texture, with its operands.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Texture {
    Sample {
        image: Handle<GlobalVariable>,
        sampler: Handle<GlobalVariable>,
        gather: Option<SwizzleComponent>,
        coordinate: Value,
        layer: Option<Value>,
        offset: Option<Value>,
        level: Level,
        compared: Option<Value>,
    },
    Load {
        image: Handle<GlobalVariable>,
        coordinate: Value,
        layer: Option<Value>,
        sample: Option<Value>,
        level: Option<Value>,
    },
    Store {
        image: Handle<GlobalVariable>,
        coordinate: Value,
        layer: Option<Value>,
        value: Value,
    },
    Size {
        image: Handle<GlobalVariable>,
        level: Option<Value>,
    },
    Levels(Handle<GlobalVariable>),
    Layers(Handle<GlobalVariable>),
    Samples(Handle<GlobalVariable>),
}

/// How a function ended.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum End {
    Returned(Option<Value>),
    /// The pixel was discarded.
    Killed,
}

/// Where the statement after this one is.
enum Flow {
    Next,
    Break,
    Continue,
    End(End),
}

/// One call's arguments and the values its expressions had when they were last emitted.
struct Frame<'m> {
    f: &'m Function,
    arguments: Vec<Value>,
    values: Vec<Option<Value>>,
    depth: usize,
}

pub(crate) struct Machine<'m> {
    module: &'m Module,
    pub(crate) globals: Shared,
    locals: FastHashMap<(usize, Handle<LocalVariable>), Value>,
    /// What a texture operation gives.
    answer: Box<dyn Fn(&Texture) -> Value + 'm>,
    /// The texture operations done so far.
    pub(crate) textures: Vec<Texture>,
    depth: usize,
    steps: usize,
    /// Whether a load past a runtime array's end gives zero and a store there does nothing, as Direct3D has them; for
    /// any other machine a load gives what no test expects, and a store there fails.
    pub(crate) kept_inside: bool,
    /// The loads past a runtime array's end so far.
    pub(crate) past: usize,
    /// Whether a pixel discarded runs on; its end is as any other's then.
    pub(crate) demotes: bool,
    /// Whether a quotient of floats is one unit in the last place above the rounded one, as a device's may be.
    pub(crate) coarse: bool,
    /// Its place among the invocations of a workgroup it runs with.
    turn: Option<(&'m Turns, u32)>,
}

/// The variables a workgroup's invocations share, by the variable.
type Shared = FastHashMap<Handle<GlobalVariable>, Value>;

/// Whose turn it is of a workgroup's invocations, which run one at a time: each to its next barrier, then the one
/// after it.
struct Turns {
    count: u32,
    /// The invocation running, the variables while none runs, how many have returned, and whether one failed.
    state: std::sync::Mutex<(u32, Shared, u32, bool)>,
    /// Where each invocation waits for its turn.
    passed: Vec<std::sync::Condvar>,
}

impl Turns {
    /// Waits for invocation `me`'s turn and takes the shared variables.
    fn wait(&self, me: u32, globals: &mut Shared) {
        let state = self
            .state
            .lock()
            .expect("no invocation fails with the state");
        let mut state = self.passed[me as usize]
            .wait_while(state, |s| s.0 != me && !s.3)
            .expect("no invocation fails with the state");
        assert!(!state.3, "another invocation failed");
        globals.extend(state.1.drain());
    }

    /// Hands the shared variables of `module` to the invocation after `me`, which is at a barrier or has
    /// `returned`.
    fn pass(&self, me: u32, module: &Module, globals: &mut Shared, returned: bool) {
        let mut state = self
            .state
            .lock()
            .expect("no invocation fails with the state");
        for (h, g) in module.global_variables.iter() {
            use naga::AddressSpace::{Storage, WorkGroup};
            if matches!(g.space, Storage { .. } | WorkGroup) {
                state
                    .1
                    .insert(h, globals.remove(&h).expect("a shared variable"));
            }
        }
        state.3 |= !returned && state.2 != 0;
        assert!(!state.3, "a barrier some invocation never reaches");
        state.2 += u32::from(returned);
        state.0 = (me + 1) % self.count;
        self.passed[state.0 as usize].notify_one();
    }
}

/// Tells the other invocations where one fails.
struct Failing<'m>(&'m Turns);

impl Drop for Failing<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
            state.3 = true;
            self.0
                .passed
                .iter()
                .for_each(std::sync::Condvar::notify_one);
        }
    }
}

/// As [`together`], of an entry point that takes its place in the workgroup.
pub(crate) fn workgroup(
    module: &Module,
    count: u32,
    backwards: bool,
    given: &[(&str, Value)],
    kept: &[&str],
) -> Vec<Value> {
    let place = |place| alloc::vec![u(place)];
    together(module, (count, backwards), given, kept, place)
}

/// As [`together`], of the first workgroup of a dispatch along x, whose entry point takes its place in the dispatch
/// and in the workgroup.
pub(crate) fn workgroup_of(
    module: &Module,
    count: u32,
    backwards: bool,
    given: &[(&str, Value)],
    kept: &[&str],
) -> Vec<Value> {
    let places = |place| alloc::vec![parts(u, &[place, 0, 0]), u(place)];
    together(module, (count, backwards), given, kept, places)
}

/// What the variables of `module` named by `kept` hold once `count` invocations of its first entry point ran
/// together on the variables `given`, each taking the arguments `places` gives for its place in the workgroup: each
/// runs to its next barrier before the one after it starts, from the first on or, `backwards`, from the last.
fn together(
    module: &Module,
    (count, backwards): (u32, bool),
    given: &[(&str, Value)],
    kept: &[&str],
    places: impl Fn(u32) -> Vec<Value> + Sync,
) -> Vec<Value> {
    let mut first = Machine::new(module);
    for (name, value) in given {
        first.set(name, value.clone());
    }
    let mut start = first.globals;
    let turns = Turns {
        count,
        state: std::sync::Mutex::new((0, Shared::default(), 0, false)),
        passed: (0..count).map(|_| std::sync::Condvar::new()).collect(),
    };
    // What is left of them is each invocation's own.
    turns.pass(count - 1, module, &mut start, false);
    std::thread::scope(|scope| {
        for turn in 0..count {
            let (turns, start, places) = (&turns, &start, &places);
            scope.spawn(move || {
                let _failing = Failing(turns);
                let mut machine = Machine::new(module);
                machine.globals = start.clone();
                turns.wait(turn, &mut machine.globals);
                machine.turn = Some((turns, turn));
                let place = if backwards { count - 1 - turn } else { turn };
                machine.enter(places(place));
                turns.pass(turn, module, &mut machine.globals, true);
            });
        }
    });
    let mut left = Machine::new(module);
    let state = turns.state.into_inner().expect("no invocation failed");
    left.globals.extend(state.1);
    kept.iter().map(|name| left.global(name).clone()).collect()
}

/// An array of `module` steps by its element and a struct's members lie apart, no slot of four words between two or
/// after the last left out: what a back end writing the module as WGSL takes for granted.
fn packed(module: &Module) {
    let mut layouter = naga::proc::Layouter::default();
    layouter.update(module.to_ctx()).expect("a layout");
    for (h, ty) in module.types.iter() {
        match &ty.inner {
            &TypeInner::Array { base, stride, .. } => {
                assert_eq!(stride, layouter[base].to_stride(), "{ty:?}");
            }
            TypeInner::Struct { members, span } => {
                let mut end = 0;
                for m in members {
                    let of = layouter[m.ty];
                    assert!((end..end + SLOT).contains(&m.offset), "{m:?} after {end}");
                    assert!(of.alignment.is_aligned(m.offset), "{m:?}");
                    end = m.offset + of.size;
                }
                assert!((end..end + SLOT).contains(span), "{ty:?}");
                assert!(layouter[h].alignment.is_aligned(*span), "{ty:?}");
            }
            _ => {}
        }
    }
}

impl<'m> Machine<'m> {
    /// `module` with every variable at its initial value, or zero, and no elements in runtime arrays.
    pub(crate) fn new(module: &'m Module) -> Machine<'m> {
        let mut m = Machine {
            module,
            globals: FastHashMap::default(),
            locals: FastHashMap::default(),
            answer: Box::new(|t| panic!("{t:?} without its answer")),
            textures: Vec::new(),
            depth: 0,
            steps: 0,
            kept_inside: false,
            past: 0,
            demotes: false,
            coarse: false,
            turn: None,
        };
        packed(module);
        for (h, g) in module.global_variables.iter() {
            if g.space == naga::AddressSpace::Handle {
                m.globals.insert(h, Value::Resource(h));
                continue;
            }
            let value = match g.init {
                Some(init) => m.constant(init),
                None => m.zero(g.ty),
            };
            m.globals.insert(h, value);
        }
        m
    }

    /// The machine with `answer` giving what texture operations give.
    pub(crate) fn textured(mut self, answer: impl Fn(&Texture) -> Value + 'm) -> Machine<'m> {
        self.answer = Box::new(answer);
        self
    }

    /// The global variable named `name`.
    pub(crate) fn named(&self, name: &str) -> Handle<GlobalVariable> {
        let mut found = self
            .module
            .global_variables
            .iter()
            .filter(|(_, g)| g.name.as_deref() == Some(name));
        let (h, _) = found
            .next()
            .unwrap_or_else(|| panic!("no variable {name}: {:?}", self.names()));
        assert!(found.next().is_none(), "two variables {name}");
        h
    }

    fn names(&self) -> Vec<&str> {
        self.module
            .global_variables
            .iter()
            .filter_map(|(_, g)| g.name.as_deref())
            .collect()
    }

    pub(crate) fn set(&mut self, name: &str, value: Value) {
        let h = self.named(name);
        if self.sized(self.module.global_variables[h].ty) {
            assert_eq!(shape(&self.globals[&h]), shape(&value), "a value of {name}");
        }
        self.globals.insert(h, value);
    }

    pub(crate) fn global(&self, name: &str) -> &Value {
        &self.globals[&self.named(name)]
    }

    /// The first entry point run with `arguments`.
    pub(crate) fn enter(&mut self, arguments: Vec<Value>) -> End {
        let module = self.module;
        self.call(&module.entry_points[0].function, arguments)
    }

    /// The function named `name` run with `arguments`; its result, where it has one.
    pub(crate) fn run(&mut self, name: &str, arguments: Vec<Value>) -> Option<Value> {
        let module = self.module;
        let mut functions = module.functions.iter().map(|(_, f)| f);
        let found = functions.find(|f| f.name.as_deref() == Some(name));
        match self.call(
            found.unwrap_or_else(|| panic!("no function {name}")),
            arguments,
        ) {
            End::Returned(v) => v,
            End::Killed => panic!("{name} discards"),
        }
    }

    fn call(&mut self, f: &'m Function, arguments: Vec<Value>) -> End {
        assert_eq!(arguments.len(), f.arguments.len(), "the arguments' count");
        self.depth += 1;
        let depth = self.depth;
        let mut frame = Frame {
            f,
            arguments,
            values: alloc::vec![None; f.expressions.len()],
            depth,
        };
        for (h, l) in f.local_variables.iter() {
            let value = match l.init {
                Some(init) => self.value(&mut frame, init),
                None => self.zero(l.ty),
            };
            self.locals.insert((depth, h), value);
        }
        let end = match self.block(&mut frame, &f.body) {
            Flow::End(end) => end,
            Flow::Next => End::Returned(None),
            Flow::Break | Flow::Continue => panic!("a jump out of no loop"),
        };
        self.depth -= 1;
        end
    }

    /// Whether type `ty` holds no array of a length known only at run time.
    fn sized(&self, ty: Handle<Type>) -> bool {
        match self.module.types[ty].inner {
            TypeInner::Array { base, size, .. } => size != ArraySize::Dynamic && self.sized(base),
            TypeInner::Struct { ref members, .. } => members.iter().all(|m| self.sized(m.ty)),
            _ => true,
        }
    }

    fn zero(&self, ty: Handle<Type>) -> Value {
        match self.module.types[ty].inner {
            TypeInner::Scalar(s) | TypeInner::Atomic(s) => Value::Scalar(s.kind, [0; LANES]),
            TypeInner::Vector { size, scalar } => {
                Value::Parts(alloc::vec![Value::Scalar(scalar.kind, [0; LANES]); size as usize])
            }
            TypeInner::Matrix {
                columns,
                rows,
                scalar,
            } => {
                let column = alloc::vec![Value::Scalar(scalar.kind, [0; LANES]); rows as usize];
                Value::Parts(alloc::vec![Value::Parts(column); columns as usize])
            }
            TypeInner::Array { base, size, .. } => match size {
                ArraySize::Constant(n) => {
                    Value::Parts(alloc::vec![self.zero(base); n.get() as usize])
                }
                _ => Value::Parts(Vec::new()),
            },
            TypeInner::Struct { ref members, .. } => {
                Value::Parts(members.iter().map(|m| self.zero(m.ty)).collect())
            }
            ref other => panic!("no zero of {other:?}"),
        }
    }

    fn constant(&self, h: Handle<Expression>) -> Value {
        match self.module.global_expressions[h] {
            Expression::Literal(l) => literal(l),
            Expression::Constant(c) => self.constant(self.module.constants[c].init),
            Expression::ZeroValue(ty) => self.zero(ty),
            Expression::Splat { size, value } => {
                Value::Parts(alloc::vec![self.constant(value); size as usize])
            }
            Expression::Compose { ty, ref components } => {
                self.composed(ty, components.iter().map(|&c| self.constant(c)).collect())
            }
            ref other => panic!("no constant {other:?}"),
        }
    }

    /// A value of type `ty` of `components`: a vector's may be vectors, whose components follow.
    fn composed(&self, ty: Handle<Type>, components: Vec<Value>) -> Value {
        let inner = &self.module.types[ty].inner;
        let (parts, count) = match *inner {
            TypeInner::Vector { size, .. } => (
                components
                    .into_iter()
                    .flat_map(|c| match c {
                        Value::Parts(parts) => parts,
                        c => alloc::vec![c],
                    })
                    .collect(),
                size as usize,
            ),
            TypeInner::Matrix { columns, .. } => (components, columns as usize),
            TypeInner::Array {
                size: ArraySize::Constant(n),
                ..
            } => (components, n.get() as usize),
            TypeInner::Struct { ref members, .. } => (components, members.len()),
            ref other => panic!("{other:?} composed"),
        };
        assert_eq!(parts.len(), count, "the parts of {inner:?}");
        Value::Parts(parts)
    }

    /// The value of expression `h`: the one it had when emitted, or for one naga never emits (a
    /// constant expression among them), its own.
    fn value(&mut self, frame: &mut Frame<'m>, h: Handle<Expression>) -> Value {
        match frame.values[h.index()].clone() {
            Some(v) => v,
            None if unemitted(frame.f, h) => self.expression(frame, h),
            None => panic!("{h:?} {:?} read before its emit", frame.f.expressions[h]),
        }
    }

    fn place(&mut self, frame: &mut Frame<'m>, h: Handle<Expression>) -> (Root, Vec<usize>) {
        match self.value(frame, h) {
            Value::Pointer(root, path) => (root, path),
            other => panic!("{other:?} is no pointer"),
        }
    }

    /// What a load from a place gives: past the end of a runtime array, which a device may answer with
    /// any value, one no test expects.
    fn read(&mut self, place: &(Root, Vec<usize>)) -> Value {
        const ANY: u32 = 0xa5a5_a5a5;
        let (inside, past) = self.inside(place);
        self.past += usize::from(past);
        let v = self.at(&inside).clone();
        match past {
            true if self.kept_inside => v.each(&|k, _| Value::Scalar(k, [0; LANES])),
            true => v.each(&|k, _| Value::Scalar(k, [ANY; LANES])),
            false => v,
        }
    }

    /// A place, at the first element of a runtime array it is past the end of, and whether it is.
    fn inside(&mut self, (root, path): &(Root, Vec<usize>)) -> ((Root, Vec<usize>), bool) {
        let mut inside = path.clone();
        let mut past = false;
        if let Root::Global(g) = *root {
            let mut ty = self.module.global_variables[g].ty;
            for at in 0..path.len() {
                ty = match self.module.types[ty].inner {
                    TypeInner::Array { base, size, .. } => {
                        let array = (*root, inside[..at].to_vec());
                        if size == ArraySize::Dynamic && path[at] >= self.at(&array).list().len() {
                            inside[at] = 0;
                            past = true;
                        }
                        base
                    }
                    TypeInner::Struct { ref members, .. } => members[path[at]].ty,
                    _ => break,
                };
            }
        }
        ((*root, inside), past)
    }

    /// Where a store or an atomic operation is done: nowhere past a runtime array's end, for a machine that keeps
    /// them inside.
    fn written(&mut self, place: (Root, Vec<usize>)) -> Option<(Root, Vec<usize>)> {
        let past = self.kept_inside && self.inside(&place).1;
        (!past).then_some(place)
    }

    fn at(&mut self, (root, path): &(Root, Vec<usize>)) -> &mut Value {
        let mut v = match *root {
            Root::Global(g) => self.globals.get_mut(&g),
            Root::Local(depth, l) => self.locals.get_mut(&(depth, l)),
        }
        .expect("a variable");
        for &at in path {
            let Value::Parts(parts) = v else {
                panic!("an element of {v:?}")
            };
            let n = parts.len();
            v = parts
                .get_mut(at)
                .unwrap_or_else(|| panic!("element {at} of {n}"));
        }
        v
    }

    fn resource(&mut self, frame: &mut Frame<'m>, h: Handle<Expression>) -> Handle<GlobalVariable> {
        match self.value(frame, h) {
            Value::Resource(g) => g,
            other => panic!("{other:?} is no texture or sampler"),
        }
    }

    fn some(&mut self, frame: &mut Frame<'m>, h: Option<Handle<Expression>>) -> Option<Value> {
        h.map(|h| self.value(frame, h))
    }

    fn texture(&mut self, t: Texture) -> Value {
        let v = (self.answer)(&t);
        self.textures.push(t);
        v
    }

    fn element(&mut self, frame: &mut Frame<'m>, base: Handle<Expression>, at: usize) -> Value {
        match self.value(frame, base) {
            Value::Pointer(root, mut path) => {
                path.push(at);
                Value::Pointer(root, path)
            }
            // An array of textures, all taken for its variable.
            Value::Resource(g) => Value::Resource(g),
            v => v
                .list()
                .get(at)
                .unwrap_or_else(|| panic!("part {at} of {v:?}"))
                .clone(),
        }
    }

    fn expression(&mut self, frame: &mut Frame<'m>, h: Handle<Expression>) -> Value {
        let module = self.module;
        match frame.f.expressions[h] {
            Expression::Literal(l) => literal(l),
            Expression::Constant(c) => self.constant(module.constants[c].init),
            Expression::ZeroValue(ty) => self.zero(ty),
            Expression::Compose { ty, ref components } => {
                let components = components.iter().map(|&c| self.value(frame, c)).collect();
                self.composed(ty, components)
            }
            Expression::Access { base, index } => {
                let at = self.value(frame, index).bits() as usize;
                self.element(frame, base, at)
            }
            Expression::AccessIndex { base, index } => self.element(frame, base, index as usize),
            Expression::Splat { size, value } => {
                Value::Parts(alloc::vec![self.value(frame, value); size as usize])
            }
            Expression::Swizzle {
                size,
                vector,
                pattern,
            } => {
                let v = self.value(frame, vector);
                Value::Parts(
                    pattern[..size as usize]
                        .iter()
                        .map(|&c| v.list()[c as usize].clone())
                        .collect(),
                )
            }
            Expression::FunctionArgument(n) => frame.arguments[n as usize].clone(),
            Expression::GlobalVariable(g) => match self.globals[&g] {
                Value::Resource(g) => Value::Resource(g),
                _ => Value::Pointer(Root::Global(g), Vec::new()),
            },
            Expression::LocalVariable(l) => Value::Pointer(Root::Local(frame.depth, l), Vec::new()),
            Expression::Load { pointer } => {
                let place = self.place(frame, pointer);
                self.read(&place)
            }
            Expression::ImageSample {
                image,
                sampler,
                gather,
                coordinate,
                array_index,
                offset,
                level,
                depth_ref,
                ..
            } => {
                let level = match level {
                    SampleLevel::Auto => Level::Auto,
                    SampleLevel::Zero => Level::Zero,
                    SampleLevel::Exact(v) => Level::Exact(self.value(frame, v)),
                    SampleLevel::Bias(v) => Level::Bias(self.value(frame, v)),
                    SampleLevel::Gradient { x, y } => {
                        Level::Gradient(self.value(frame, x), self.value(frame, y))
                    }
                };
                let t = Texture::Sample {
                    image: self.resource(frame, image),
                    sampler: self.resource(frame, sampler),
                    gather,
                    coordinate: self.value(frame, coordinate),
                    layer: self.some(frame, array_index),
                    offset: self.some(frame, offset),
                    level,
                    compared: self.some(frame, depth_ref),
                };
                self.texture(t)
            }
            Expression::ImageLoad {
                image,
                coordinate,
                array_index,
                sample,
                level,
            } => {
                let t = Texture::Load {
                    image: self.resource(frame, image),
                    coordinate: self.value(frame, coordinate),
                    layer: self.some(frame, array_index),
                    sample: self.some(frame, sample),
                    level: self.some(frame, level),
                };
                self.texture(t)
            }
            Expression::ImageQuery { image, query } => {
                let image = self.resource(frame, image);
                let t = match query {
                    ImageQuery::Size { level } => Texture::Size {
                        image,
                        level: self.some(frame, level),
                    },
                    ImageQuery::NumLevels => Texture::Levels(image),
                    ImageQuery::NumLayers => Texture::Layers(image),
                    ImageQuery::NumSamples => Texture::Samples(image),
                };
                self.texture(t)
            }
            Expression::Unary { op, expr } => self
                .value(frame, expr)
                .each(&|k, lanes| Value::Scalar(k, lanes.map(|x| unary(op, k, x)))),
            Expression::Binary { op, left, right } => {
                let (left, right) = (self.value(frame, left), self.value(frame, right));
                let value = binary(op, &left, &right);
                match value {
                    Value::Scalar(ScalarKind::Float, lanes)
                        if self.coarse && op == BinaryOperator::Divide =>
                    {
                        Value::Scalar(ScalarKind::Float, lanes.map(|v| v + 1))
                    }
                    value => value,
                }
            }
            Expression::Select {
                condition,
                accept,
                reject,
            } => {
                let condition = self.value(frame, condition);
                let (accept, reject) = (self.value(frame, accept), self.value(frame, reject));
                selected(&condition, &accept, &reject)
            }
            Expression::Derivative { axis, expr, .. } => {
                let lane = match axis {
                    DerivativeAxis::X => 1,
                    DerivativeAxis::Y => 2,
                    DerivativeAxis::Width => panic!("a width derivative"),
                };
                self.value(frame, expr).each(&|k, lanes| {
                    assert_eq!(k, ScalarKind::Float, "a derivative");
                    f(f32::from_bits(lanes[lane]) - f32::from_bits(lanes[0]))
                })
            }
            Expression::Relational { fun, argument } => {
                let v = self.value(frame, argument);
                let class = |of: fn(f32) -> bool| {
                    v.each(&|_, lanes| {
                        let lanes = lanes.map(|bits| of(f32::from_bits(bits)).into());
                        Value::Scalar(ScalarKind::Bool, lanes)
                    })
                };
                match fun {
                    RelationalFunction::IsNan => return class(f32::is_nan),
                    RelationalFunction::IsInf => return class(f32::is_infinite),
                    _ => {}
                }
                let lane = |n: usize| {
                    let mut each = v.list().iter().map(|c| match *c {
                        Value::Scalar(ScalarKind::Bool, lanes) => lanes[n] != 0,
                        ref other => panic!("{fun:?} of {other:?}"),
                    });
                    match fun {
                        RelationalFunction::All => each.all(|x| x),
                        RelationalFunction::Any => each.any(|x| x),
                        other => panic!("{other:?}"),
                    }
                };
                Value::Scalar(ScalarKind::Bool, core::array::from_fn(|n| lane(n).into()))
            }
            Expression::Math {
                fun,
                arg,
                arg1,
                arg2,
                arg3,
            } => {
                let mut args = alloc::vec![self.value(frame, arg)];
                for a in [arg1, arg2, arg3].into_iter().flatten() {
                    args.push(self.value(frame, a));
                }
                math(fun, &args)
            }
            Expression::As {
                expr,
                kind,
                convert,
            } => self.value(frame, expr).each(&|from, lanes| {
                Value::Scalar(kind, lanes.map(|x| converted(from, kind, convert, x)))
            }),
            Expression::ArrayLength(pointer) => {
                let place = self.place(frame, pointer);
                u(self.at(&place).list().len() as u32)
            }
            ref other => panic!("{other:?} is not run"),
        }
    }

    fn block(&mut self, frame: &mut Frame<'m>, block: &'m Block) -> Flow {
        for s in block.iter() {
            match self.statement(frame, s) {
                Flow::Next => {}
                flow => return flow,
            }
        }
        Flow::Next
    }

    fn statement(&mut self, frame: &mut Frame<'m>, s: &'m Statement) -> Flow {
        self.steps += 1;
        assert!(self.steps < STEPS, "the program does not end");
        match *s {
            Statement::Emit(ref range) => {
                for h in range.clone() {
                    let v = self.expression(frame, h);
                    frame.values[h.index()] = Some(v);
                }
            }
            Statement::Block(ref b) => return self.block(frame, b),
            Statement::If {
                condition,
                ref accept,
                ref reject,
            } => {
                let taken = match self.value(frame, condition).bits() {
                    0 => reject,
                    _ => accept,
                };
                return self.block(frame, taken);
            }
            Statement::Switch {
                selector,
                ref cases,
            } => {
                let selector = self.value(frame, selector);
                let named = |v: &SwitchValue| match *v {
                    SwitchValue::I32(v) => selector == i(v),
                    SwitchValue::U32(v) => selector == u(v),
                    SwitchValue::Default => false,
                };
                let at = cases
                    .iter()
                    .position(|c| named(&c.value))
                    .or_else(|| cases.iter().position(|c| c.value == SwitchValue::Default));
                for case in &cases[at.expect("a default case")..] {
                    match self.block(frame, &case.body) {
                        Flow::Next if case.fall_through => {}
                        Flow::Next | Flow::Break => break,
                        flow => return flow,
                    }
                }
            }
            Statement::Loop {
                ref body,
                ref continuing,
                break_if,
            } => loop {
                match self.block(frame, body) {
                    Flow::Next | Flow::Continue => {}
                    Flow::Break => break,
                    end => return end,
                }
                match self.block(frame, continuing) {
                    Flow::Next => {}
                    _ => panic!("a jump out of a continuing block"),
                }
                if break_if.is_some_and(|c| self.value(frame, c).bits() != 0) {
                    break;
                }
                self.steps += 1;
                assert!(self.steps < STEPS, "the program does not end");
            },
            Statement::Break => return Flow::Break,
            Statement::Continue => return Flow::Continue,
            Statement::Return { value } => {
                let value = self.some(frame, value);
                return Flow::End(End::Returned(value));
            }
            // WGSL's `discard` makes the pixel a helper, which runs on.
            Statement::Kill if self.demotes => {}
            Statement::Kill => return Flow::End(End::Killed),
            Statement::ControlBarrier(_) => {
                if let Some((turns, me)) = self.turn {
                    turns.pass(me, self.module, &mut self.globals, false);
                    turns.wait(me, &mut self.globals);
                }
            }
            Statement::MemoryBarrier(_) => {}
            Statement::Store { pointer, value } => {
                let value = self.value(frame, value);
                let place = self.place(frame, pointer);
                if let Some(place) = self.written(place) {
                    let to = self.at(&place);
                    assert_eq!(shape(to), shape(&value), "a store of another type");
                    *to = value;
                }
            }
            Statement::ImageStore {
                image,
                coordinate,
                array_index,
                value,
            } => {
                let t = Texture::Store {
                    image: self.resource(frame, image),
                    coordinate: self.value(frame, coordinate),
                    layer: self.some(frame, array_index),
                    value: self.value(frame, value),
                };
                self.textures.push(t);
            }
            Statement::Atomic {
                pointer,
                ref fun,
                value,
                result,
            } => {
                let value = self.value(frame, value);
                let compared = match *fun {
                    AtomicFunction::Exchange { compare } => self.some(frame, compare),
                    _ => None,
                };
                let place = self.place(frame, pointer);
                let old = self.read(&place);
                let exchanged = compared.as_ref().is_none_or(|c| *c == old);
                if exchanged && let Some(place) = self.written(place) {
                    let new = atomic(fun, &old, &value);
                    *self.at(&place) = new;
                }
                if let Some(h) = result {
                    frame.values[h.index()] = Some(match compared {
                        Some(_) => Value::Parts(alloc::vec![old, b(exchanged)]),
                        None => old,
                    });
                }
            }
            Statement::Call {
                function,
                ref arguments,
                result,
            } => {
                let arguments = arguments.iter().map(|&a| self.value(frame, a)).collect();
                let module = self.module;
                match self.call(&module.functions[function], arguments) {
                    End::Killed => return Flow::End(End::Killed),
                    End::Returned(v) => {
                        assert_eq!(v.is_some(), result.is_some(), "a call's result");
                        if let Some(h) = result {
                            frame.values[h.index()] = v;
                        }
                    }
                }
            }
            ref other => panic!("{other:?} is not run"),
        }
        Flow::Next
    }
}

/// Whether naga never emits expression `h` of `f`: a constant one, or one that names something.
fn unemitted(f: &Function, h: Handle<Expression>) -> bool {
    match f.expressions[h] {
        Expression::Compose { ref components, .. } => components.iter().all(|&c| unemitted(f, c)),
        Expression::Splat { value, .. } => unemitted(f, value),
        ref e => e.needs_pre_emit(),
    }
}

/// `v` with every scalar's bits left out.
fn shape(v: &Value) -> Value {
    v.each(&|k, _| Value::Scalar(k, [0; LANES]))
}

fn literal(l: Literal) -> Value {
    match l {
        Literal::F32(v) => f(v),
        Literal::U32(v) => u(v),
        Literal::I32(v) => i(v),
        Literal::Bool(v) => b(v),
        other => panic!("{other:?}"),
    }
}

fn unary(op: UnaryOperator, k: ScalarKind, x: u32) -> u32 {
    match (op, k) {
        (UnaryOperator::Negate, ScalarKind::Float) => (-f32::from_bits(x)).to_bits(),
        (UnaryOperator::Negate, ScalarKind::Sint) => x.wrapping_neg(),
        (UnaryOperator::LogicalNot, ScalarKind::Bool) => x ^ 1,
        (UnaryOperator::BitwiseNot, ScalarKind::Sint | ScalarKind::Uint) => !x,
        other => panic!("{other:?}"),
    }
}

fn binary(op: BinaryOperator, left: &Value, right: &Value) -> Value {
    use BinaryOperator as O;
    paired(left, right, &|(k, x), (l, y)| {
        if matches!(op, O::ShiftLeft | O::ShiftRight) {
            assert_eq!(l, ScalarKind::Uint, "a shift's count");
        } else {
            assert_eq!(k, l, "the operands of {op:?}");
        }
        let compared = matches!(
            op,
            O::Equal | O::NotEqual | O::Less | O::LessEqual | O::Greater | O::GreaterEqual
        );
        let kind = if compared { ScalarKind::Bool } else { k };
        Value::Scalar(
            kind,
            core::array::from_fn(|n| arithmetic(op, k, x[n], y[n])),
        )
    })
}

fn arithmetic(op: BinaryOperator, k: ScalarKind, x: u32, y: u32) -> u32 {
    use BinaryOperator as O;
    fn order<T: PartialOrd>(op: O, x: T, y: T) -> Option<u32> {
        Some(u32::from(match op {
            O::Equal => x == y,
            O::NotEqual => x != y,
            O::Less => x < y,
            O::LessEqual => x <= y,
            O::Greater => x > y,
            O::GreaterEqual => x >= y,
            _ => return None,
        }))
    }
    match k {
        ScalarKind::Float => {
            let [x, y] = [x, y].map(f32::from_bits);
            order(op, x, y).unwrap_or_else(|| {
                match op {
                    O::Add => x + y,
                    O::Subtract => x - y,
                    O::Multiply => x * y,
                    O::Divide => x / y,
                    O::Modulo => x % y,
                    other => panic!("{other:?} of floats"),
                }
                .to_bits()
            })
        }
        ScalarKind::Bool => match op {
            O::LogicalAnd | O::And => x & y,
            O::LogicalOr | O::InclusiveOr => x | y,
            O::Equal => u32::from(x == y),
            O::NotEqual => u32::from(x != y),
            other => panic!("{other:?} of booleans"),
        },
        ScalarKind::Sint | ScalarKind::Uint => {
            let [a, b] = [x, y].map(u32::cast_signed);
            let signed = k == ScalarKind::Sint;
            let ordered = if signed {
                order(op, a, b)
            } else {
                order(op, x, y)
            };
            ordered.unwrap_or_else(|| match op {
                O::Add => x.wrapping_add(y),
                O::Subtract => x.wrapping_sub(y),
                O::Multiply => x.wrapping_mul(y),
                O::Divide if signed => a.checked_div(b).unwrap_or(a).cast_unsigned(),
                O::Divide => x.checked_div(y).unwrap_or(x),
                O::Modulo if signed => a.checked_rem(b).unwrap_or(0).cast_unsigned(),
                O::Modulo => x.checked_rem(y).unwrap_or(0),
                O::And => x & y,
                O::InclusiveOr => x | y,
                O::ExclusiveOr => x ^ y,
                O::ShiftLeft => x << (y % u32::BITS),
                O::ShiftRight if signed => (a >> (y % u32::BITS)).cast_unsigned(),
                O::ShiftRight => x >> (y % u32::BITS),
                other => panic!("{other:?} of integers"),
            })
        }
        other => panic!("{op:?} of {other:?}"),
    }
}

/// `accept` where `condition` holds, else `reject`, by component where it is a vector.
fn selected(condition: &Value, accept: &Value, reject: &Value) -> Value {
    assert_eq!(shape(accept), shape(reject), "the two values of a select");
    match *condition {
        Value::Scalar(ScalarKind::Bool, chosen) => paired(accept, reject, &|(k, x), (_, y)| {
            Value::Scalar(
                k,
                core::array::from_fn(|n| if chosen[n] != 0 { x[n] } else { y[n] }),
            )
        }),
        ref c => Value::Parts(
            c.list()
                .iter()
                .zip(accept.list().iter().zip(reject.list()))
                .map(|(c, (x, y))| selected(c, x, y))
                .collect(),
        ),
    }
}

fn converted(from: ScalarKind, to: ScalarKind, convert: Option<u8>, x: u32) -> u32 {
    use ScalarKind::{Bool, Float, Sint, Uint};
    if convert.is_none() {
        assert!(from != Bool && to != Bool, "a boolean's bits");
        return x;
    }
    match (from, to) {
        (Float, Uint) => f32::from_bits(x) as u32,
        (Float, Sint) => (f32::from_bits(x) as i32).cast_unsigned(),
        (Float, Bool) => u32::from(f32::from_bits(x) != 0.0),
        (Uint | Bool, Float) => (x as f32).to_bits(),
        (Sint, Float) => (x.cast_signed() as f32).to_bits(),
        (Sint | Uint, Bool) => u32::from(x != 0),
        _ => x,
    }
}

fn atomic(fun: &AtomicFunction, old: &Value, value: &Value) -> Value {
    use BinaryOperator as O;
    match *fun {
        AtomicFunction::Add => binary(O::Add, old, value),
        AtomicFunction::Subtract => binary(O::Subtract, old, value),
        AtomicFunction::And => binary(O::And, old, value),
        AtomicFunction::InclusiveOr => binary(O::InclusiveOr, old, value),
        AtomicFunction::ExclusiveOr => binary(O::ExclusiveOr, old, value),
        AtomicFunction::Min => math(MathFunction::Min, &[old.clone(), value.clone()]),
        AtomicFunction::Max => math(MathFunction::Max, &[old.clone(), value.clone()]),
        AtomicFunction::Exchange { .. } => {
            assert_eq!(shape(old), shape(value), "an exchange of another type");
            value.clone()
        }
    }
}

fn math(fun: MathFunction, args: &[Value]) -> Value {
    use MathFunction as M;
    assert_eq!(args.len(), fun.argument_count(), "the arguments of {fun:?}");
    match fun {
        M::Length => {
            let squares = math(M::Dot, &[args[0].clone(), args[0].clone()]);
            math(M::Sqrt, &[squares])
        }
        M::Distance => {
            let apart = binary(BinaryOperator::Subtract, &args[0], &args[1]);
            math(M::Length, &[apart])
        }
        M::Dot => {
            let products = binary(BinaryOperator::Multiply, &args[0], &args[1]);
            products
                .list()
                .iter()
                .cloned()
                .reduce(|x, y| binary(BinaryOperator::Add, &x, &y))
                .expect("components")
        }
        MathFunction::Unpack2x16float => {
            let half = |at: u32| {
                let whole = |bits: u32| of_half((bits >> at) as u16).to_bits();
                args[0].each(&|_, lanes| Value::Scalar(ScalarKind::Float, lanes.map(whole)))
            };
            Value::Parts(alloc::vec![half(0), half(16)])
        }
        MathFunction::Pack2x16float => {
            let halves = |v: &Value| match *v {
                Value::Scalar(ScalarKind::Float, lanes) => {
                    lanes.map(|v| to_half(f32::from_bits(v)))
                }
                ref other => panic!("{other:?} packed"),
            };
            let (low, high) = (halves(&args[0].list()[0]), halves(&args[0].list()[1]));
            let packed = |n: usize| u32::from(low[n]) | u32::from(high[n]) << 16;
            Value::Scalar(ScalarKind::Uint, core::array::from_fn(packed))
        }
        _ => component(fun, args),
    }
}

/// The float a half is, a number of 5 bits of exponent and 10 of fraction.
fn of_half(half: u16) -> f32 {
    let (exponent, fraction) = (half >> 10 & 31, f32::from(half & 0x3ff));
    let size = match exponent {
        0 => fraction * 2f32.powi(-24),
        31 if fraction == 0.0 => f32::INFINITY,
        31 => f32::NAN,
        e => (1024.0 + fraction) * 2f32.powi(i32::from(e) - 25),
    };
    if half >> 15 == 1 { -size } else { size }
}

/// The half nearest `v`, of two as near the one of an even fraction.
fn to_half(v: f32) -> u16 {
    let sign = ((v.to_bits() >> 31) as u16) << 15;
    let size = v.abs();
    if size.is_nan() {
        return sign | 0x7e00;
    }
    if size >= 65520.0 {
        return sign | 0x7c00;
    }
    // Steps of the fraction in the exponent's range, the least for what is below the least exponent.
    let exponent = if size < 2f32.powi(-14) {
        -14
    } else {
        size.to_bits() as i32 >> 23
    };
    let exponent = if exponent == -14 { -14 } else { exponent - 127 };
    let steps = (size * 2f32.powi(10 - exponent)).round_ties_even() as i32;
    sign | (steps + ((exponent + 14) << 10)) as u16
}

/// `fun` of `args`, component by component.
fn component(fun: MathFunction, args: &[Value]) -> Value {
    if let Value::Parts(first) = &args[0] {
        let part = |n: usize| {
            let args: Vec<Value> = args
                .iter()
                .map(|a| match a {
                    Value::Parts(parts) => parts[n].clone(),
                    a => a.clone(),
                })
                .collect();
            component(fun, &args)
        };
        return Value::Parts((0..first.len()).map(part).collect());
    }
    let Value::Scalar(k, _) = args[0] else {
        panic!("{fun:?} of {args:?}")
    };
    let lane = |n: usize| -> u32 {
        let bits: Vec<u32> = args
            .iter()
            .map(|a| match *a {
                Value::Scalar(_, lanes) => lanes[n],
                ref other => panic!("{fun:?} of {other:?}"),
            })
            .collect();
        match k {
            ScalarKind::Float => {
                let x: Vec<f32> = bits.iter().map(|&b| f32::from_bits(b)).collect();
                let y = floats(fun, &x);
                // A device may give zero for a subnormal result (WGSL, 15.7.2): this one does.
                if y.is_subnormal() { 0 } else { y.to_bits() }
            }
            ScalarKind::Sint => integers(fun, true, &bits),
            ScalarKind::Uint => integers(fun, false, &bits),
            other => panic!("{fun:?} of {other:?}"),
        }
    };
    let same = args
        .iter()
        .all(|a| matches!(a, Value::Scalar(l, _) if *l == k));
    assert!(
        same || matches!(fun, MathFunction::ExtractBits | MathFunction::InsertBits),
        "{fun:?} of {args:?}"
    );
    Value::Scalar(k, core::array::from_fn(lane))
}

fn floats(fun: MathFunction, x: &[f32]) -> f32 {
    use MathFunction as M;
    match (fun, x) {
        (M::Abs, &[x]) => x.abs(),
        (M::Min, &[x, y]) => x.min(y),
        (M::Max, &[x, y]) => x.max(y),
        (M::Clamp, &[x, low, high]) => x.max(low).min(high),
        (M::Floor, &[x]) => x.floor(),
        (M::Ceil, &[x]) => x.ceil(),
        (M::Trunc, &[x]) => x.trunc(),
        (M::Round, &[x]) => x.round_ties_even(),
        (M::Fract, &[x]) => x - x.floor(),
        (M::Sin, &[x]) => x.sin(),
        (M::Cos, &[x]) => x.cos(),
        (M::Exp2, &[x]) => x.exp2(),
        (M::Log2, &[x]) => x.log2(),
        (M::Sqrt, &[x]) => x.sqrt(),
        (M::Pow, &[x, y]) => x.powf(y),
        (M::Fma, &[x, y, z]) => x.mul_add(y, z),
        (M::Mix, &[x, y, t]) => x * (1.0 - t) + y * t,
        other => panic!("{other:?}"),
    }
}

fn integers(fun: MathFunction, signed: bool, x: &[u32]) -> u32 {
    use MathFunction as M;
    let less = |x: u32, y: u32| match signed {
        true => x.cast_signed() < y.cast_signed(),
        false => x < y,
    };
    let field = |offset: u32, count: u32| {
        let offset = offset.min(u32::BITS);
        (offset, count.min(u32::BITS - offset))
    };
    let ones = |count: u32| ((1u64 << count) - 1) as u32;
    match (fun, x) {
        (M::Abs, &[x]) if signed => x.cast_signed().wrapping_abs().cast_unsigned(),
        (M::Abs, &[x]) => x,
        (M::Sign, &[x]) if signed => x.cast_signed().signum().cast_unsigned(),
        (M::Min, &[x, y]) => {
            if less(y, x) {
                y
            } else {
                x
            }
        }
        (M::Max, &[x, y]) => {
            if less(x, y) {
                y
            } else {
                x
            }
        }
        (M::Clamp, &[x, low, high]) => {
            let x = if less(x, low) { low } else { x };
            if less(high, x) { high } else { x }
        }
        (M::CountOneBits, &[x]) => x.count_ones(),
        (M::CountLeadingZeros, &[x]) => x.leading_zeros(),
        (M::CountTrailingZeros, &[x]) => x.trailing_zeros(),
        (M::ReverseBits, &[x]) => x.reverse_bits(),
        (M::FirstTrailingBit, &[0]) => u32::MAX,
        (M::FirstTrailingBit, &[x]) => x.trailing_zeros(),
        (M::FirstLeadingBit, &[x]) => {
            let x = if signed && x.cast_signed() < 0 { !x } else { x };
            x.checked_ilog2().unwrap_or(u32::MAX)
        }
        (M::ExtractBits, &[x, offset, count]) => {
            let (offset, count) = field(offset, count);
            let bits = (u64::from(x) >> offset) as u32 & ones(count);
            let negative = signed && count > 0 && bits >> (count - 1) & 1 != 0;
            if negative { bits | !ones(count) } else { bits }
        }
        (M::InsertBits, &[x, new, offset, count]) => {
            let (offset, count) = field(offset, count);
            let mask = (u64::from(ones(count)) << offset) as u32;
            x & !mask | (u64::from(new) << offset) as u32 & mask
        }
        other => panic!("{other:?}"),
    }
}
