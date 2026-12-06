//! Parsed source identity and acquired objective/hit-score resets. Predicate
//! support is separate: an unported objective never becomes an empty program.
use super::State;

pub struct Loaded {
    request: crate::mission_selection::LoadRequest,
    pub scenario: usize,
    pub slot: usize,
    pub required: i32,
    pub prefix: Vec<u8>,
    /// Parsed objective counter. Pending pickup, suppression
    /// and clock fields still require their own actual owners.
    pub counter: u32,
    /// Independent source hit score, reset after successful parsing. This is
    /// neither objective credit nor a fabricated completion/notice producer.
    hit_score: u32,
}
impl Loaded {
    /// Call once for the actual successfully parsed mission, retaining this
    /// owner across frames. No objective, cinematic or world readiness is granted.
    /// Prototype PS2 mission_init remains an unknown navigation route. The
    /// read_mission literal lookup found no match; no PC loader identity follows.
    pub fn from_parsed(packet: &crate::mission_loading::PreparedMission) -> Result<Self, String> {
        packet
            .mission
            .as_ref()
            .ok_or("parsed progress mission absent")?;
        let world = packet
            .world
            .as_ref()
            .ok_or("parsed progress world absent")?;
        let scenario = packet
            .scenario_index
            .ok_or("parsed progress scenario absent")?;
        let record = world
            .scenarios
            .get(scenario)
            .ok_or("parsed progress record absent")?;
        if record.kind != 2 || record.name != packet.request.mission_name {
            return Err("parsed progress record differs from selected source mission".into());
        }
        let prefix = record.name.as_bytes().to_vec();
        if prefix.len() > 31 || !prefix.is_ascii() || prefix.contains(&0) {
            return Err("parsed progress prefix outside acquired notice profile".into());
        }
        let slot = crate::mission_slot::index(world, &record.name)?;
        let mut progress = State::default();
        progress.parsed();
        Ok(Self {
            request: packet.request.clone(),
            scenario,
            slot,
            required: record.parameter as i32,
            prefix,
            counter: progress.counter,
            hit_score: 0,
        })
    }
    pub fn hit_score(&self) -> u32 {
        self.hit_score
    }
    pub(crate) fn credit_hit(&mut self, amount: u32) {
        self.hit_score = self.hit_score.wrapping_add(amount);
    }
    pub fn matches(
        &self,
        packet: &crate::mission_loading::PreparedMission,
    ) -> Result<bool, String> {
        if self.request != packet.request {
            return Ok(false);
        }
        let world = packet
            .world
            .as_ref()
            .ok_or("progress current world absent")?;
        let record = world
            .scenarios
            .get(self.scenario)
            .ok_or("progress current record absent")?;
        Ok(packet.scenario_index == Some(self.scenario)
            && record.kind == 2
            && record.name == packet.request.mission_name
            && record.name.as_bytes() == self.prefix
            && record.parameter as i32 == self.required
            && crate::mission_slot::index(world, &record.name)? == self.slot)
    }
}
