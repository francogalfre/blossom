use blossom_domain::time::EpochMilliseconds;

use crate::state::ToastIdentifier;
use crate::updates::UpdateConditions;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signal {
    ToastElapsed(ToastIdentifier),
    CueElapsed(u64),
    FullScreenChanged { is_in_front: bool },
    ScreenFillingChanged { is_in_front: bool },
    PointerOverToastChanged { is_over: bool },
    IndicatorsAged { round: u64 },
    UpdateConditionsReported(UpdateConditions),
    AlarmRang { at: EpochMilliseconds },
    AutomationRefused(String),
}
