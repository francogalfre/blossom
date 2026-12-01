use blossom_protocol::plugin::{HostReply, Refusal};
use extism_pdk::{Error, Json};

pub(crate) fn settled<Answer>(
    reply: Result<Json<HostReply<Answer>>, Error>,
) -> Result<Answer, Refusal> {
    match reply {
        Ok(Json(HostReply::Answered(answer))) => Ok(answer),
        Ok(Json(HostReply::Refused(refusal))) => Err(refusal),
        Err(_) => Err(Refusal::Failed),
    }
}
