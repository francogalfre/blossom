use wasmtime::{AsContextMut, Instance, Result, TypedFunc};

#[derive(Clone)]
pub(super) struct Exports {
    pub(super) initialize: TypedFunc<(), ()>,
    pub(super) start: TypedFunc<i32, i32>,
    pub(super) limit_stack: TypedFunc<i32, ()>,
    pub(super) allocate: TypedFunc<i32, i32>,
    pub(super) free: TypedFunc<i32, ()>,
    pub(super) evaluate: TypedFunc<(i32, i32, i32, i32), i32>,
    pub(super) call: TypedFunc<(i32, i32, i32, i32), i32>,
    pub(super) global: TypedFunc<(), i32>,
    pub(super) undefined: TypedFunc<(), i32>,
    pub(super) new_object: TypedFunc<(), i32>,
    pub(super) new_string: TypedFunc<(i32, i32), i32>,
    pub(super) new_host_function: TypedFunc<(i32, i32, i32), i32>,
    pub(super) property: TypedFunc<(i32, i32), i32>,
    pub(super) set_property: TypedFunc<(i32, i32, i32), i32>,
    pub(super) string: TypedFunc<(i32, i32), i32>,
    pub(super) free_string: TypedFunc<i32, ()>,
    pub(super) free_value: TypedFunc<i32, ()>,
    pub(super) is_exception: TypedFunc<i32, i32>,
    pub(super) is_string: TypedFunc<i32, i32>,
    pub(super) is_function: TypedFunc<i32, i32>,
    pub(super) exception: TypedFunc<(), i32>,
    pub(super) is_job_pending: TypedFunc<(), i32>,
    pub(super) execute_pending_job: TypedFunc<(), i32>,
    pub(super) promise_state: TypedFunc<i32, i32>,
    pub(super) promise_result: TypedFunc<i32, i32>,
}

impl Exports {
    pub(super) fn of(instance: &Instance, mut store: impl AsContextMut) -> Result<Self> {
        let mut store = store.as_context_mut();
        Ok(Self {
            initialize: instance.get_typed_func(&mut store, "_initialize")?,
            start: instance.get_typed_func(&mut store, "qjs_init2")?,
            limit_stack: instance.get_typed_func(&mut store, "qjs_set_max_stack_size")?,
            allocate: instance.get_typed_func(&mut store, "wasm_malloc")?,
            free: instance.get_typed_func(&mut store, "wasm_free")?,
            evaluate: instance.get_typed_func(&mut store, "qjs_eval")?,
            call: instance.get_typed_func(&mut store, "qjs_call")?,
            global: instance.get_typed_func(&mut store, "qjs_get_global")?,
            undefined: instance.get_typed_func(&mut store, "qjs_get_undefined")?,
            new_object: instance.get_typed_func(&mut store, "qjs_new_object")?,
            new_string: instance.get_typed_func(&mut store, "qjs_new_string")?,
            new_host_function: instance.get_typed_func(&mut store, "qjs_new_host_function")?,
            property: instance.get_typed_func(&mut store, "qjs_get_prop_string")?,
            set_property: instance.get_typed_func(&mut store, "qjs_set_prop_string")?,
            string: instance.get_typed_func(&mut store, "qjs_get_string_len")?,
            free_string: instance.get_typed_func(&mut store, "qjs_free_cstring")?,
            free_value: instance.get_typed_func(&mut store, "qjs_free_value")?,
            is_exception: instance.get_typed_func(&mut store, "qjs_is_exception")?,
            is_string: instance.get_typed_func(&mut store, "qjs_is_string")?,
            is_function: instance.get_typed_func(&mut store, "qjs_is_function")?,
            exception: instance.get_typed_func(&mut store, "qjs_get_exception")?,
            is_job_pending: instance.get_typed_func(&mut store, "qjs_is_job_pending")?,
            execute_pending_job: instance.get_typed_func(&mut store, "qjs_execute_pending_job")?,
            promise_state: instance.get_typed_func(&mut store, "qjs_promise_state")?,
            promise_result: instance.get_typed_func(&mut store, "qjs_promise_result")?,
        })
    }
}
