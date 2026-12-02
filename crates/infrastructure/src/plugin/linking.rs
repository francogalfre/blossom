use std::sync::Arc;

use extism::{Error, Function, PTR, UserData, ValType};

use super::capabilities::Capabilities;
use super::function::HostFunction;

pub(super) fn functions(capabilities: &Arc<Capabilities>) -> [Function; HostFunction::ALL.len()] {
    HostFunction::ALL.map(|function| linked(function, Arc::clone(capabilities)))
}

fn linked(function: HostFunction, capabilities: Arc<Capabilities>) -> Function {
    let inputs: Vec<ValType> = if function.takes_a_request() {
        vec![PTR]
    } else {
        Vec::new()
    };
    Function::new(
        function.name(),
        inputs,
        [PTR],
        UserData::new(()),
        move |plugin, inputs, outputs, _| {
            let request = match inputs.first() {
                Some(input) => plugin.memory_get_val::<&[u8]>(input)?.to_vec(),
                None => Vec::new(),
            };
            let time_left = plugin.time_remaining();
            let reply = capabilities
                .answer(function, &request, time_left)
                .map_err(Error::msg)?;
            plugin.memory_set_val(&mut outputs[0], reply.as_slice())
        },
    )
}
