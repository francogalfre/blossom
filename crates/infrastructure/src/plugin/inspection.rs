use blossom_application::plugin::PluginFailure;
use wasmparser::{
    FunctionBody, MemoryType, Parser, Payload, TableType, TypeRef, Validator, WasmFeatures,
};

use super::text::flattened;

const BINARY_MAGIC: &[u8] = b"\0asm";
const MAXIMUM_FUNCTION_COUNT: u32 = 16_384;
const MAXIMUM_FUNCTION_SIZE: u64 = 64 * 1024;
const MAXIMUM_LOCAL_COUNT: u32 = 512;
const MAXIMUM_CODE_SIZE: u32 = 4 * 1024 * 1024;
const MAXIMUM_COMPILATION_COST: u64 = 64 * 1024 * 1024;
const MAXIMUM_MEMORY_PAGES: u64 = 256;
const MAXIMUM_TABLE_SIZE: u64 = 65_536;
const MAXIMUM_TABLE_COUNT: u32 = 4;
const MAXIMUM_DETAIL_LENGTH: usize = 256;
const STARTING_EXPORTS: [&str; 4] = ["_start", "_initialize", "__wasm_call_ctors", "hs_init"];

pub(super) fn inspect(module: &[u8]) -> Result<(), PluginFailure> {
    if !module.starts_with(BINARY_MAGIC) {
        return Err(PluginFailure::Unreadable(
            "it is not a WebAssembly module in its binary form".to_owned(),
        ));
    }
    Validator::new_with_features(WasmFeatures::WASM2)
        .validate_all(module)
        .map_err(|error| unreadable(&error))?;

    let mut compilation_cost: u64 = 0;
    for payload in Parser::new(0).parse_all(module) {
        match payload.map_err(|error| unreadable(&error))? {
            Payload::StartSection { .. } => {
                return Err(unsupported("a function that runs when it starts"));
            }
            Payload::ImportSection(imports) => {
                for import in imports.into_imports() {
                    let import = import.map_err(|error| unreadable(&error))?;
                    if !matches!(import.ty, TypeRef::Func(_)) {
                        return Err(unsupported("an import that is not a function"));
                    }
                }
            }
            Payload::ExportSection(exports) => {
                for export in exports {
                    let export = export.map_err(|error| unreadable(&error))?;
                    if STARTING_EXPORTS.contains(&export.name) {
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
                    within_the_table(&table.map_err(|error| unreadable(&error))?.ty)?;
                }
            }
            Payload::CodeSectionStart { count, size, .. } => {
                if count > MAXIMUM_FUNCTION_COUNT || size > MAXIMUM_CODE_SIZE {
                    return Err(PluginFailure::TooLarge);
                }
            }
            Payload::CodeSectionEntry(function) => {
                compilation_cost = compilation_cost.saturating_add(cost_of(&function)?);
                if compilation_cost > MAXIMUM_COMPILATION_COST {
                    return Err(PluginFailure::TooLarge);
                }
            }
            _ => {}
        }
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

fn cost_of(function: &FunctionBody) -> Result<u64, PluginFailure> {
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
    Ok(size * (u64::from(local_count) + 1))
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
    use crate::plugin::fixture::{assembled, tally};
    use crate::plugin::sandbox;

    #[test]
    fn the_sample_plugin_is_within_every_limit() {
        assert_eq!(inspect(&tally()), Ok(()));
        let cost: u64 = Parser::new(0)
            .parse_all(&tally())
            .filter_map(|payload| match payload {
                Ok(Payload::CodeSectionEntry(function)) => cost_of(&function).ok(),
                _ => None,
            })
            .sum();
        assert!(cost < MAXIMUM_COMPILATION_COST / 4);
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
    fn a_function_too_large_to_compile_quickly_is_refused_before_it_is_compiled() {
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
            sandbox::describe(assembled(&with_body(
                MAXIMUM_FUNCTION_SIZE as usize / 3 + 1
            ))),
            Err(PluginFailure::TooLarge)
        );
        assert!(asked.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn the_costliest_module_a_plugin_may_be_compiles_in_little_time() {
        let costly = costly_functions(MAXIMUM_COMPILATION_COST);
        assert_eq!(inspect(&costly), Ok(()));

        let described = sandbox::describe(costly);

        assert!(matches!(described, Err(PluginFailure::Unreadable(_))));
        assert_eq!(
            sandbox::describe(costly_functions(MAXIMUM_COMPILATION_COST * 2)),
            Err(PluginFailure::TooLarge)
        );
    }

    fn costly_functions(cost: u64) -> Vec<u8> {
        let branch_count = MAXIMUM_FUNCTION_SIZE as usize / 20;
        let mut branches = String::new();
        for number in 0..branch_count {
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
        let module = assembled(&format!("(module {function})"));
        let cost_of_one: u64 = Parser::new(0)
            .parse_all(&module)
            .filter_map(|payload| match payload {
                Ok(Payload::CodeSectionEntry(function)) => cost_of(&function).ok(),
                _ => None,
            })
            .sum();
        let count = usize::try_from(cost / cost_of_one).unwrap();
        assembled(&format!("(module {})", function.repeat(count)))
    }

    fn exporting(name: &str) -> String {
        format!(r#"(module (func (export "{name}") (result i32) (i32.const 0)))"#)
    }
}
