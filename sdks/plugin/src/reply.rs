use blossom_protocol::plugin::{HostReply, Refusal};
use extism_pdk::{FromBytes, Json, ManagedMemory, Memory, ToMemory};
use serde::Serialize;
use serde::de::DeserializeOwned;

pub(crate) type HostFunction = unsafe extern "C" fn(u64) -> u64;

pub(crate) fn asked<Request: Serialize, Answer: DeserializeOwned>(
    function: HostFunction,
    request: Request,
) -> Result<Answer, Refusal> {
    let request = Json(request)
        .to_memory()
        .map(ManagedMemory::from)
        .map_err(|_| Refusal::Failed)?;
    replied(unsafe { function(request.offset()) })
}

pub(crate) fn replied<Answer: DeserializeOwned>(offset: u64) -> Result<Answer, Refusal> {
    let reply = Memory::find(offset).ok_or(Refusal::Failed)?;
    let bytes = reply.to_vec();
    reply.free();
    match Json::<HostReply<Answer>>::from_bytes(&bytes) {
        Ok(Json(HostReply::Answered(answer))) => Ok(answer),
        Ok(Json(HostReply::Refused(refusal))) => Err(refusal),
        Err(_) => Err(Refusal::Failed),
    }
}
