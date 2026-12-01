use blossom_application::plugin::PluginFailure;
use wasmparser::{
    BlockType, CompositeInnerType, ElementItems, FuncToValidate, FuncValidatorAllocations,
    FunctionBody, MemoryType, Operator, Parser, Payload, TableType, TypeRef, TypeSectionReader,
    ValidPayload, Validator, ValidatorResources, WasmFeatures,
};

use super::text::{MAXIMUM_DETAIL_LENGTH, flattened};

const BINARY_MAGIC: &[u8] = b"\0asm";
const MAXIMUM_TYPE_COUNT: u32 = 1_024;
const MAXIMUM_PARAMETER_COUNT: usize = 32;
const MAXIMUM_RESULT_COUNT: usize = 1;
const MAXIMUM_FUNCTION_COUNT: u32 = 16_384;
const MAXIMUM_FUNCTION_SIZE: u64 = 64 * 1024;
const MAXIMUM_LOCAL_COUNT: u32 = 512;
const MAXIMUM_CODE_SIZE: u32 = 4 * 1024 * 1024;
const MAXIMUM_COMPILATION_COST: u64 = 64 * 1024 * 1024;
const MAXIMUM_MEMORY_PAGES: u64 = 256;
const MAXIMUM_TABLE_SIZE: u64 = 65_536;
const MAXIMUM_TABLE_COUNT: u32 = 4;
const MAXIMUM_SEGMENT_COUNT: u32 = 1_024;
const MAXIMUM_GLOBAL_COUNT: u32 = 1_024;
const MAXIMUM_EXPORT_COUNT: u32 = 1_024;
const BRANCH_COST: u64 = 200;
const CALL_COST: u64 = 40;
const STARTING_EXPORTS: [&str; 4] = ["_start", "_initialize", "__wasm_call_ctors", "hs_init"];
const MODULE: Profile = Profile {
    nesting: 256,
    is_unbounded_table_allowed: false,
    initializer: None,
};

pub(super) struct Profile {
    pub(super) nesting: u64,
    pub(super) is_unbounded_table_allowed: bool,
    pub(super) initializer: Option<&'static str>,
}

struct Shape {
    nesting: u64,
    branches: u64,
    calls: u64,
}

struct Inspection<'profile> {
    profile: &'profile Profile,
    parameter_counts: Vec<usize>,
    function_types: Vec<u32>,
    inspected_functions: usize,
    compilation_cost: u64,
}

pub(super) fn inspect(module: &[u8]) -> Result<(), PluginFailure> {
    inspect_as(module, &MODULE)
}

pub(super) fn inspect_as(module: &[u8], profile: &Profile) -> Result<(), PluginFailure> {
    inspected(module, profile).map(|_| ())
}

fn inspected<'profile>(
    module: &[u8],
    profile: &'profile Profile,
) -> Result<Inspection<'profile>, PluginFailure> {
    if !module.starts_with(BINARY_MAGIC) {
        return Err(PluginFailure::Unreadable(
            "it is not a WebAssembly module in its binary form".to_owned(),
        ));
    }
    let mut validator = Validator::new_with_features(WasmFeatures::WASM2);
    let mut inspection = Inspection {
        profile,
        parameter_counts: Vec::new(),
        function_types: Vec::new(),
        inspected_functions: 0,
        compilation_cost: 0,
    };
    for payload in Parser::new(0).parse_all(module) {
        let payload = payload.map_err(|error| unreadable(&error))?;
        match validator
            .payload(&payload)
            .map_err(|error| unreadable(&error))?
        {
            ValidPayload::Func(function, body) => {
                let height = highest_stack_of(function, &body)?;
                inspection.read_function(&body, height)?;
            }
            _ => inspection.read(payload)?,
        }
    }
    Ok(inspection)
}

impl Inspection<'_> {
    fn read(&mut self, payload: Payload) -> Result<(), PluginFailure> {
        match payload {
            Payload::StartSection { .. } => {
                return Err(unsupported("a function that runs when it starts"));
            }
            Payload::TypeSection(types) => self.read_types(types)?,
            Payload::ImportSection(imports) => {
                for import in imports.into_imports() {
                    let import = import.map_err(|error| unreadable(&error))?;
                    if !matches!(import.ty, TypeRef::Func(_)) {
                        return Err(unsupported("an import that is not a function"));
                    }
                }
            }
            Payload::FunctionSection(functions) => {
                for function in functions {
                    self.function_types
                        .push(function.map_err(|error| unreadable(&error))?);
                }
            }
            Payload::ExportSection(exports) => {
                within(exports.count(), MAXIMUM_EXPORT_COUNT)?;
                for export in exports {
                    let export = export.map_err(|error| unreadable(&error))?;
                    let is_allowed = self.profile.initializer == Some(export.name);
                    if STARTING_EXPORTS.contains(&export.name) && !is_allowed {
                        return Err(unsupported("an export that runs when it starts"));
                    }
                }
            }
            Payload::MemorySection(memories) => {
                for memory in memories {
                    within_the_memory(&memory.map_err(|error| unreadable(&error))?)?;
                }
            }
            Payload::TableSection(tables) => {
                if tables.count() > MAXIMUM_TABLE_COUNT {
                    return Err(unsupported("more tables than a plugin may have"));
                }
                for table in tables {
                    let table = table.map_err(|error| unreadable(&error))?.ty;
                    if !self.profile.is_unbounded_table_allowed {
                        within_the_table(&table)?;
                    }
                }
            }
            Payload::GlobalSection(globals) => within(globals.count(), MAXIMUM_GLOBAL_COUNT)?,
            Payload::DataSection(segments) => within(segments.count(), MAXIMUM_SEGMENT_COUNT)?,
            Payload::ElementSection(segments) => {
                within(segments.count(), MAXIMUM_SEGMENT_COUNT)?;
                let mut entries: u64 = 0;
                for segment in segments {
                    entries += match segment.map_err(|error| unreadable(&error))?.items {
                        ElementItems::Functions(items) => u64::from(items.count()),
                        ElementItems::Expressions(_, items) => u64::from(items.count()),
                    };
                }
                if entries > MAXIMUM_TABLE_SIZE {
                    return Err(PluginFailure::TooLarge);
                }
            }
            Payload::CodeSectionStart { count, size, .. }
                if count > MAXIMUM_FUNCTION_COUNT || size > MAXIMUM_CODE_SIZE =>
            {
                return Err(PluginFailure::TooLarge);
            }
            _ => {}
        }
        Ok(())
    }

    fn read_function(
        &mut self,
        function: &FunctionBody,
        stack_height: u64,
    ) -> Result<(), PluginFailure> {
        let parameter_count = self
            .function_types
            .get(self.inspected_functions)
            .and_then(|kind| self.parameter_counts.get(*kind as usize))
            .copied()
            .unwrap_or(MAXIMUM_PARAMETER_COUNT);
        self.inspected_functions += 1;
        let variables = parameter_count as u64 + stack_height;
        self.compilation_cost = self.compilation_cost.saturating_add(cost_of(
            function,
            variables,
            self.profile.nesting,
        )?);
        if self.compilation_cost > MAXIMUM_COMPILATION_COST {
            return Err(PluginFailure::TooLarge);
        }
        Ok(())
    }

    fn read_types(&mut self, types: TypeSectionReader) -> Result<(), PluginFailure> {
        for group in types {
            for kind in group.map_err(|error| unreadable(&error))?.into_types() {
                let (parameters, results) = match &kind.composite_type.inner {
                    CompositeInnerType::Func(function) => {
                        (function.params().len(), function.results().len())
                    }
                    _ => (0, 0),
                };
                if parameters > MAXIMUM_PARAMETER_COUNT {
                    return Err(PluginFailure::TooLarge);
                }
                if results > MAXIMUM_RESULT_COUNT {
                    return Err(unsupported("a function that returns several values"));
                }
                self.parameter_counts.push(parameters);
            }
        }
        within(
            u32::try_from(self.parameter_counts.len()).unwrap_or(u32::MAX),
            MAXIMUM_TYPE_COUNT,
        )
    }
}

fn within(count: u32, maximum: u32) -> Result<(), PluginFailure> {
    if count > maximum {
        return Err(PluginFailure::TooLarge);
    }
    Ok(())
}

fn within_the_memory(memory: &MemoryType) -> Result<(), PluginFailure> {
    if memory.initial > MAXIMUM_MEMORY_PAGES {
        return Err(unsupported("more memory than a plugin may have"));
    }
    Ok(())
}

fn within_the_table(table: &TableType) -> Result<(), PluginFailure> {
    let is_bounded = table
        .maximum
        .is_some_and(|maximum| maximum <= MAXIMUM_TABLE_SIZE);
    if !is_bounded || table.initial > MAXIMUM_TABLE_SIZE {
        return Err(unsupported("a table without a small maximum"));
    }
    Ok(())
}

fn highest_stack_of(
    function: FuncToValidate<ValidatorResources>,
    body: &FunctionBody,
) -> Result<u64, PluginFailure> {
    let mut validator = function.into_validator(FuncValidatorAllocations::default());
    let mut reader = body.get_binary_reader();
    validator
        .read_locals(&mut reader)
        .map_err(|error| unreadable(&error))?;
    let mut highest = 0;
    while !reader.eof() {
        let offset = reader.original_position();
        reader
            .visit_operator(&mut validator.visitor(offset))
            .and_then(|visited| visited)
            .map_err(|error| unreadable(&error))?;
        highest = highest.max(validator.operand_stack_height());
    }
    let offset = reader.original_position();
    reader
        .finish_expression(&validator.visitor(offset))
        .map_err(|error| unreadable(&error))?;
    Ok(u64::from(highest))
}

fn cost_of(
    function: &FunctionBody,
    other_variables: u64,
    nesting: u64,
) -> Result<u64, PluginFailure> {
    let range = function.range();
    let size = range.end - range.start;
    let mut local_count: u32 = 0;
    for locals in function
        .get_locals_reader()
        .map_err(|error| unreadable(&error))?
    {
        let (count, _) = locals.map_err(|error| unreadable(&error))?;
        local_count = local_count.saturating_add(count);
    }
    if size > MAXIMUM_FUNCTION_SIZE || local_count > MAXIMUM_LOCAL_COUNT {
        return Err(PluginFailure::TooLarge);
    }
    let shape = shape_of(function, nesting)?;
    let variables = u64::from(local_count) + other_variables + 1;
    Ok(size * variables
        + shape.nesting.pow(3)
        + shape.branches.pow(2)
        + shape.branches * BRANCH_COST
        + shape.calls * CALL_COST)
}

fn shape_of(function: &FunctionBody, nesting: u64) -> Result<Shape, PluginFailure> {
    let mut depth: u64 = 0;
    let mut deepest: u64 = 0;
    let mut branches: u64 = 0;
    let mut calls: u64 = 0;
    for operator in function
        .get_operators_reader()
        .map_err(|error| unreadable(&error))?
    {
        match operator.map_err(|error| unreadable(&error))? {
            Operator::Block { blockty } | Operator::Loop { blockty } | Operator::If { blockty } => {
                if matches!(blockty, BlockType::FuncType(_)) {
                    return Err(unsupported("a block that takes or returns several values"));
                }
                depth += 1;
                deepest = deepest.max(depth);
                branches += 1;
            }
            Operator::End => depth = depth.saturating_sub(1),
            Operator::Else
            | Operator::BrIf { .. }
            | Operator::CallIndirect { .. }
            | Operator::MemoryGrow { .. }
            | Operator::MemoryFill { .. }
            | Operator::MemoryCopy { .. }
            | Operator::MemoryInit { .. } => branches += 1,
            Operator::Call { .. }
            | Operator::RefFunc { .. }
            | Operator::I32TruncF32S
            | Operator::I32TruncF32U
            | Operator::I32TruncF64S
            | Operator::I32TruncF64U
            | Operator::I64TruncF32S
            | Operator::I64TruncF32U
            | Operator::I64TruncF64S
            | Operator::I64TruncF64U => calls += 1,
            Operator::TableGet { .. }
            | Operator::TableSet { .. }
            | Operator::TableGrow { .. }
            | Operator::TableSize { .. }
            | Operator::TableFill { .. }
            | Operator::TableCopy { .. }
            | Operator::TableInit { .. }
            | Operator::ElemDrop { .. } => {
                return Err(unsupported("an instruction that works on a table"));
            }
            Operator::BrTable { targets } => branches += u64::from(targets.len()) + 1,
            _ => {}
        }
    }
    if deepest > nesting {
        return Err(PluginFailure::TooLarge);
    }
    Ok(Shape {
        nesting: deepest,
        branches,
        calls,
    })
}

fn unsupported(what: &str) -> PluginFailure {
    PluginFailure::Unsupported(format!("it has {what}"))
}

fn unreadable(error: &wasmparser::BinaryReaderError) -> PluginFailure {
    PluginFailure::Unreadable(flattened(&error.to_string(), MAXIMUM_DETAIL_LENGTH))
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;
    use std::time::{Duration, Instant};

    use super::*;
    use crate::plugin::fixture::{assembled, unoptimized_tally};
    use crate::plugin::sandbox;
    use blossom_application::plugin::PluginKind;

    #[test]
    fn the_sample_plugin_is_within_every_limit_several_times_over() {
        let inspection = inspected(&unoptimized_tally(), &MODULE).unwrap();

        assert!(inspection.compilation_cost < MAXIMUM_COMPILATION_COST / 4);
    }

    #[test]
    fn only_the_binary_form_of_a_module_is_read() {
        for module in [&b"(module)"[..], b"", b"\0as", b"\0asm", b"not a module"] {
            assert!(matches!(inspect(module), Err(PluginFailure::Unreadable(_))));
        }
        assert_eq!(inspect(&assembled("(module)")), Ok(()));
    }

    #[test]
    fn a_module_that_would_run_before_it_is_asked_is_refused() {
        for module in [
            "(module (func $start) (start $start))".to_owned(),
            exporting("_start"),
            exporting("_initialize"),
            exporting("__wasm_call_ctors"),
            exporting("hs_init"),
        ] {
            assert!(
                matches!(
                    inspect(&assembled(&module)),
                    Err(PluginFailure::Unsupported(_))
                ),
                "{module}"
            );
        }
        assert_eq!(inspect(&assembled(&exporting("describe"))), Ok(()));
    }

    #[test]
    fn a_module_asks_for_no_more_memory_or_tables_than_a_plugin_may_have() {
        for module in [
            "(module (memory 257))",
            "(module (table 1 funcref))",
            "(module (table 1 65537 funcref))",
            "(module (table 1 8 funcref) (table 1 8 funcref) (table 1 8 funcref) (table 1 8 funcref) (table 1 8 funcref))",
            r#"(module (import "host" "memory" (memory 1)))"#,
            r#"(module (import "host" "table" (table 1 8 funcref)))"#,
            r#"(module (import "host" "global" (global i32)))"#,
        ] {
            assert!(
                matches!(
                    inspect(&assembled(module)),
                    Err(PluginFailure::Unsupported(_))
                ),
                "{module}"
            );
        }
        for module in [
            "(module (memory 256))",
            "(module (memory 1 65536))",
            "(module (table 146 146 funcref))",
            "(module (table 1 65536 funcref))",
            r#"(module (import "extism:host/env" "alloc" (func (param i64) (result i64))))"#,
        ] {
            assert_eq!(inspect(&assembled(module)), Ok(()), "{module}");
        }
    }

    #[test]
    fn a_module_that_uses_more_than_the_second_version_of_webassembly_is_refused() {
        for module in [
            "(module (memory 1) (memory 1))",
            "(module (memory 1 1 shared))",
            "(module (memory i64 1))",
            "(module (type (struct (field i32))))",
            "(module (type (array i8)))",
            "(module (tag))",
            "(module (func $again (return_call $again)))",
        ] {
            assert!(
                matches!(
                    inspect(&assembled(module)),
                    Err(PluginFailure::Unreadable(_))
                ),
                "{module}"
            );
        }
    }

    #[test]
    fn a_module_that_moves_values_in_bulk_is_refused() {
        let several = "(module (func (result i32 i32) (i32.const 1) (i32.const 2)))";
        let wide_block =
            "(module (func (param i32) (local.get 0) (block (param i32) (result i32)) (drop)))";
        for module in [several, wide_block] {
            assert!(
                matches!(
                    inspect(&assembled(module)),
                    Err(PluginFailure::Unsupported(_))
                ),
                "{module}"
            );
        }
        assert_eq!(
            inspect(&assembled(&with_parameters(MAXIMUM_PARAMETER_COUNT))),
            Ok(())
        );
        assert_eq!(
            inspect(&assembled(&with_parameters(MAXIMUM_PARAMETER_COUNT + 1))),
            Err(PluginFailure::TooLarge)
        );
    }

    #[test]
    fn a_function_too_large_or_too_deep_is_refused_before_it_is_compiled() {
        let with_locals =
            |count: u32| format!("(module (func (local {})))", "i32 ".repeat(count as usize));
        let with_body = |operations: usize| {
            format!(
                "(module (func {}))",
                "(drop (i32.const 1))".repeat(operations)
            )
        };
        let asked = Instant::now();

        assert_eq!(
            inspect(&assembled(&with_locals(MAXIMUM_LOCAL_COUNT))),
            Ok(())
        );
        assert_eq!(
            inspect(&assembled(&with_locals(MAXIMUM_LOCAL_COUNT + 1))),
            Err(PluginFailure::TooLarge)
        );
        assert_eq!(inspect(&assembled(&with_body(1_000))), Ok(()));
        assert_eq!(
            sandbox::describe(
                PluginKind::Module,
                assembled(&with_body(MAXIMUM_FUNCTION_SIZE as usize / 3 + 1))
            ),
            Err(PluginFailure::TooLarge)
        );
        assert_eq!(
            inspect(&assembled(&nested_loops(MODULE.nesting, 1))),
            Ok(())
        );
        assert_eq!(
            sandbox::describe(
                PluginKind::Module,
                assembled(&nested_loops(MODULE.nesting + 1, 1))
            ),
            Err(PluginFailure::TooLarge)
        );
        assert!(asked.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn values_left_on_the_stack_count_as_variables_to_compile() {
        let shallow = inspected(&assembled(&summing(10, 1)), &MODULE).unwrap();
        let deep = inspected(&assembled(&summing(1_000, 1)), &MODULE).unwrap();

        assert!(deep.compilation_cost > shallow.compilation_cost * 1_000);
        assert_eq!(
            sandbox::describe(PluginKind::Module, assembled(&summing(8_000, 1))),
            Err(PluginFailure::TooLarge)
        );
    }

    #[test]
    fn branches_cost_their_square_to_compile() {
        let checking = |shape: String| inspect(&assembled(&shape));

        assert_eq!(checking(calling_indirectly(6_000, 1)), Ok(()));
        assert_eq!(
            checking(calling_indirectly(12_000, 1)),
            Err(PluginFailure::TooLarge)
        );
        assert_eq!(
            checking(calling_indirectly(3_000, 8)),
            Err(PluginFailure::TooLarge)
        );
        assert_eq!(checking(branching(6_000)), Ok(()));
        assert_eq!(checking(branching(10_500)), Err(PluginFailure::TooLarge));
    }

    #[test]
    fn branches_and_calls_across_the_whole_module_add_up() {
        let checking = |shape: String| inspect(&assembled(&shape));
        let calling = |calls: usize, count: usize| {
            format!(
                "(module (func $callee) {})",
                format!("(func {})", "(call $callee)".repeat(calls)).repeat(count)
            )
        };

        assert_eq!(checking(calling_indirectly(20, 1_000)), Ok(()));
        let referring = format!(
            "(module (func $referred) (elem declare func $referred) {} {})",
            format!("(func {})", "(call $referred)".repeat(20_000)).repeat(64),
            format!("(func {})", "(drop (ref.func $referred))".repeat(20_000)).repeat(27)
        );
        for module in [
            referring,
            calling_indirectly(45, 16_000),
            calling_indirectly(20, 16_000),
            calling_indirectly(100, 5_000),
            calling(20_000, 100),
        ] {
            assert_eq!(checking(module), Err(PluginFailure::TooLarge));
        }
    }

    #[test]
    fn a_module_that_works_on_its_tables_is_refused() {
        for instruction in [
            "(drop (table.get 0 (local.get 0)))",
            "(table.set 0 (local.get 0) (ref.null func))",
            "(drop (table.grow 0 (ref.null func) (local.get 0)))",
            "(drop (table.size 0))",
            "(table.fill 0 (local.get 0) (ref.null func) (local.get 0))",
            "(table.copy (local.get 0) (local.get 0) (local.get 0))",
            "(table.init 0 (local.get 0) (local.get 0) (local.get 0))",
            "(elem.drop 0)",
        ] {
            let module = format!(
                "(module (table 8 8 funcref) (elem func) (func (param i32) {instruction}))"
            );
            assert!(
                matches!(
                    inspect(&assembled(&module)),
                    Err(PluginFailure::Unsupported(_))
                ),
                "{instruction}"
            );
        }
    }

    #[test]
    fn a_module_with_more_entries_than_a_table_holds_is_refused() {
        let with_entries = |count: usize| {
            format!(
                "(module (func $entry) (elem func {}))",
                "$entry ".repeat(count)
            )
        };

        assert_eq!(inspect(&assembled(&with_entries(1_000))), Ok(()));
        assert_eq!(
            inspect(&assembled(&with_entries(MAXIMUM_TABLE_SIZE as usize + 1))),
            Err(PluginFailure::TooLarge)
        );
    }

    #[test]
    fn the_costliest_modules_a_plugin_may_be_compile_and_one_step_further_does_not() {
        let asked = Instant::now();
        let cost_of_summing = inspected(&assembled(&summing(2_000, 1)), &MODULE)
            .unwrap()
            .compilation_cost;
        let summing_count = usize::try_from(MAXIMUM_COMPILATION_COST / cost_of_summing).unwrap();
        for costly in [
            branching_on_every_local(MAXIMUM_COMPILATION_COST),
            assembled(&nested_loops(MODULE.nesting, 3)),
            assembled(&summing(2_000, summing_count)),
            assembled(&calling_indirectly(7_900, 1)),
        ] {
            assert_eq!(inspect(&costly), Ok(()));
            assert!(matches!(
                sandbox::describe(PluginKind::Module, costly),
                Err(PluginFailure::Unreadable(_))
            ));
        }
        assert!(asked.elapsed() < Duration::from_secs(120));

        assert_eq!(
            sandbox::describe(
                PluginKind::Module,
                branching_on_every_local(MAXIMUM_COMPILATION_COST * 2)
            ),
            Err(PluginFailure::TooLarge)
        );
        assert_eq!(
            sandbox::describe(
                PluginKind::Module,
                assembled(&nested_loops(MODULE.nesting, 4))
            ),
            Err(PluginFailure::TooLarge)
        );
    }

    fn branching_on_every_local(cost: u64) -> Vec<u8> {
        let mut branches = String::new();
        for number in 0..MAXIMUM_FUNCTION_SIZE as usize / 20 {
            let local = number % MAXIMUM_LOCAL_COUNT as usize;
            let _ = write!(
                branches,
                "(if (local.get {local}) (then (local.set {local} (i32.const 1))) (else (local.set {local} (i32.const 2))))"
            );
        }
        let function = format!(
            "(func (local {}) {branches})",
            "i32 ".repeat(MAXIMUM_LOCAL_COUNT as usize)
        );
        let one = assembled(&format!("(module {function})"));
        let cost_of_one: u64 = Parser::new(0)
            .parse_all(&one)
            .filter_map(|payload| match payload {
                Ok(Payload::CodeSectionEntry(function)) => {
                    cost_of(&function, 0, MODULE.nesting).ok()
                }
                _ => None,
            })
            .sum();
        let count = usize::try_from(cost / cost_of_one).unwrap();
        assembled(&format!("(module {})", function.repeat(count)))
    }

    fn nested_loops(depth: u64, count: usize) -> String {
        let depth = usize::try_from(depth).unwrap();
        let function = format!(
            "(func (param i32) {} {})",
            "loop ".repeat(depth),
            "local.get 0 br_if 0 end ".repeat(depth)
        );
        format!("(module {})", function.repeat(count))
    }

    fn summing(values: usize, count: usize) -> String {
        let pushed: String = (0..values)
            .map(|value| format!("(i32.mul (local.get 0) (i32.const {value}))"))
            .collect();
        let function = format!(
            "(func (param i32) (result i32) {pushed} {})",
            "i32.add ".repeat(values - 1)
        );
        format!("(module {})", function.repeat(count))
    }

    fn calling_indirectly(calls: usize, count: usize) -> String {
        let function = format!(
            "(func (param i32) {})",
            "(call_indirect (type $kind) (local.get 0))".repeat(calls)
        );
        format!(
            "(module (type $kind (func)) (table 8 8 funcref) {})",
            function.repeat(count)
        )
    }

    fn branching(branches: usize) -> String {
        format!(
            "(module (func (param i32) {}))",
            "(if (local.get 0) (then (nop)))".repeat(branches)
        )
    }

    fn with_parameters(count: usize) -> String {
        format!("(module (func (param {})))", "i32 ".repeat(count))
    }

    fn exporting(name: &str) -> String {
        format!(r#"(module (func (export "{name}") (result i32) (i32.const 0)))"#)
    }
}
