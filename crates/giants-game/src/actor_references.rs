//! Per-object reference matrices over immutable class resources. Only the
//! ordinary single/mixed update is implemented; actor callbacks remain separate.
use crate::{animation_references::Resolution, procedural_aim::Matrix, specification::Prepared};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Update {
    pub updated: bool,
    pub evaluated: usize,
    pub cached_nodes: usize,
    pub missing_nodes: usize,
}
/// Read-only storage observation, including constructor-cleared unsampled slots.
/// This is not permission to use an unsampled buffer as a current pose.
pub struct Storage<'a> {
    pub sampled: bool,
    pub matrices: &'a [Matrix],
}
#[derive(Clone)]
pub struct Owned {
    specification: Arc<Prepared>,
    matrices: Vec<Matrix>,
    nodes: BTreeMap<u8, Vec<Option<usize>>>,
    sampled: bool,
    sample: Option<(u8, u32)>,
    current_sample: Option<crate::animation_channels::Channels>,
    mixed: BTreeMap<String, crate::animation_mixing::FlagMemo>,
    mixed_poses: BTreeMap<String, crate::animation_mixing::PoseMemo>,
}
impl std::fmt::Debug for Owned {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ActorReferences")
            .field("class", &self.specification.class)
            .field("references", &self.matrices.len())
            .field("sampled", &self.sampled)
            .finish_non_exhaustive()
    }
}
impl Owned {
    pub fn new(specification: Arc<Prepared>) -> Result<Self, &'static str> {
        if !specification.needs.is_empty() {
            return Err("reference resources have unresolved preparation needs");
        }
        let count = specification.metadata.references.names.len();
        if count > 127 {
            return Err("reference count exceeds the acquired ordinary profile");
        }
        Ok(Self {
            specification,
            // Native allocation clears all 17 words, including undeclared slots.
            matrices: vec![
                Matrix {
                    flags: 0,
                    values: [0.; 16]
                };
                count
            ],
            nodes: BTreeMap::new(),
            sampled: false,
            sample: None,
            current_sample: None,
            mixed: BTreeMap::new(),
            mixed_poses: BTreeMap::new(),
        })
    }
    pub fn specification(&self) -> &Arc<Prepared> {
        &self.specification
    }
    pub fn matrices(&self) -> &[Matrix] {
        &self.matrices
    }
    /// Sample a serialized node through this actor's existing ANM caches.
    /// The tick is already in ANM coordinates, not seconds. Reusing an epoch
    /// deliberately retains its matrix even when the requested tick changes.
    /// This returns the raw hierarchy matrix before reference corrections and
    /// does not publish new current reference storage or animation channels.
    /// Prototype PS2 `kabuto_attack_or_eat` is an unknown navigation route for
    /// the attack consumer; no prototype ABI or layout is imported here.
    pub fn retained_node_matrix(
        &mut self,
        specification: &Arc<Prepared>,
        slot: u8,
        node: usize,
        tick: i32,
        epoch: u32,
    ) -> Result<Matrix, String> {
        if epoch == 0 || !Arc::ptr_eq(&self.specification, specification) {
            return Err(
                "retained node requires its actual resource owner and nonzero epoch".into(),
            );
        }
        let descriptor = self
            .specification
            .animations
            .get(&slot)
            .ok_or("retained node animation descriptor absent")?;
        descriptor.animation.node(node).map_err(|e| e.to_string())?;
        let name = descriptor.name.to_ascii_lowercase();
        let mut memos = [self.mixed.get(&name).cloned().unwrap_or_default()];
        let mut poses = [self.mixed_poses.get(&name).cloned().unwrap_or_default()];
        let matrix = crate::animation_mixing::matrix_with_flags(
            &[crate::animation_mixing::Frame {
                animation: 0,
                node: Some(node),
                tick,
                backup: false,
                transition: Some(0.),
            }],
            &[&descriptor.animation],
            epoch,
            &mut memos,
            &mut poses,
        )
        .map_err(|e| e.to_string())?
        .ok_or("retained node hierarchy returned no matrix")?;
        let [memo] = memos;
        let [pose] = poses;
        self.mixed.insert(name.clone(), memo);
        self.mixed_poses.insert(name, pose);
        Ok(matrix)
    }
    /// Evaluate this specification into another actor's shared matrix storage.
    /// Resource/node caches stay separate, while undeclared matrix slots retain
    /// the latest shared values. Both publications remain unchanged on failure.
    /// `storage` remains authoritative between evaluations; this context holds
    /// only its last produced result, not a second live storage allocation.
    pub fn update_shared_current(
        &mut self,
        storage: &mut Self,
        channels: &crate::animation_channels::Channels,
        epoch: u32,
    ) -> Result<Update, String> {
        if epoch == 0 {
            return Err("shared reference epoch must be nonzero".into());
        }
        if self.matrices.len() != storage.matrices.len() {
            return Err("shared reference storage has a different slot count".into());
        }
        if channels[0][0] == 254 {
            return Ok(Update::default());
        }
        let mut next = self.clone();
        next.matrices.clone_from(&storage.matrices);
        next.sampled = storage.sampled;
        next.sample = None;
        next.current_sample = None;
        let update = next.update_current(channels, epoch)?;
        storage.matrices.clone_from(&next.matrices);
        storage.sampled = next.sampled;
        // The bytes are current, but no longer a sample of the storage owner's
        // own channels/specification. Do not certify that previous binding.
        storage.sample = None;
        storage.current_sample = None;
        *self = next;
        Ok(update)
    }
    pub fn sampled(&self) -> bool {
        self.sampled
    }
    /// The caller supplies an actually selected single clip and its owned clock.
    /// This does not implement native channel blending or advance the clock.
    /// Failed updates preserve the previous matrices and node cache atomically.
    pub fn update_unblended(&mut self, slot: u8, seconds: f32) -> Result<Update, String> {
        if slot == 254 {
            return Ok(Update::default());
        }
        let spec = &self.specification;
        let descriptor = spec
            .animations
            .get(&slot)
            .ok_or("reference clip descriptor absent")?;
        let tick = crate::model_pose::seconds_tick(descriptor.animation.timeline, seconds)?;
        let mut nodes = self
            .nodes
            .get(&slot)
            .cloned()
            .unwrap_or_else(|| vec![None; self.matrices.len()]);
        let mut matrices = self.matrices.clone();
        let mut update = Update {
            updated: true,
            ..Default::default()
        };
        for (index, name) in spec.metadata.references.names.iter().enumerate() {
            if name.is_none() {
                continue;
            }
            let resolution = spec
                .metadata
                .references
                .resolve_cached(&descriptor.animation, &mut nodes, index)
                .map_err(|e| e.to_string())?;
            matrices[index] = match resolution.node() {
                Some(node) => {
                    update.evaluated += 1;
                    update.cached_nodes += usize::from(matches!(resolution, Resolution::Cached(_)));
                    crate::animation_references::node_matrix(&descriptor.animation, node, tick)
                        .map_err(|e| e.to_string())?
                }
                None => {
                    update.missing_nodes += 1;
                    Matrix::identity()
                }
            };
        }
        for (index, matrix) in matrices.iter_mut().enumerate() {
            *matrix = crate::animation_links::apply(index as u8, *matrix, &spec.corrections)
                .map_err(|e| e.to_string())?;
        }
        self.matrices = matrices;
        self.nodes.insert(slot, nodes);
        self.sampled = true;
        self.sample = Some((slot, seconds.to_bits()));
        self.current_sample = None;
        Ok(update)
    }
    fn frames(
        &self,
        channels: &crate::animation_channels::Channels,
    ) -> Result<Vec<crate::animation_frames::Frame>, String> {
        let mut descriptors = vec![None; 256];
        for (&slot, d) in &self.specification.animations {
            descriptors[usize::from(slot)] = Some(crate::animation_frames::Descriptor {
                timeline: d.animation.timeline,
                flags: d.template.flags,
            });
        }
        crate::animation_frames::select(
            channels,
            &descriptors,
            crate::arithmetic::Precision::Double53,
        )
        .map_err(Into::into)
    }
    /// Follow the selected current/backup frames with native epoch caches.
    /// All writes are staged. Procedural callbacks remain explicit errors.
    pub fn update_current(
        &mut self,
        channels: &crate::animation_channels::Channels,
        epoch: u32,
    ) -> Result<Update, String> {
        if epoch == 0 {
            return Err("mixed reference epoch must be nonzero".into());
        }
        if channels[0][0] == 254 {
            return Ok(Update::default());
        }
        let frames = self.frames(channels)?;
        if frames.is_empty() {
            let mut matrices = self.matrices.clone();
            for (reference, matrix) in matrices.iter_mut().enumerate() {
                *matrix = crate::animation_links::apply(
                    reference as u8,
                    *matrix,
                    &self.specification.corrections,
                )
                .map_err(|e| e.to_string())?;
            }
            self.matrices = matrices;
            self.sample = None;
            self.current_sample = None;
            return Ok(Update::default());
        }
        let spec = &self.specification;
        let mut names = Vec::<String>::new();
        let mut sources = Vec::<&giants_formats::anm::Animation>::new();
        let mut memos = Vec::new();
        let mut poses = Vec::new();
        let mut indices = Vec::new();
        for frame in &frames {
            let d = spec
                .animations
                .get(&frame.descriptor)
                .ok_or("mixed reference descriptor absent")?;
            let name = d.name.to_ascii_lowercase();
            let index = if let Some(index) = names.iter().position(|n| n == &name) {
                if sources[index].bytes() != d.animation.bytes() {
                    return Err("mixed reference animation identity rebound".into());
                }
                index
            } else {
                let index = names.len();
                memos.push(self.mixed.get(&name).cloned().unwrap_or_default());
                poses.push(self.mixed_poses.get(&name).cloned().unwrap_or_default());
                sources.push(&d.animation);
                names.push(name);
                index
            };
            indices.push(index);
        }
        let mut nodes = self.nodes.clone();
        let mut matrices = self.matrices.clone();
        let mut update = Update {
            updated: true,
            ..Default::default()
        };
        for (reference, name) in spec.metadata.references.names.iter().enumerate() {
            if name.is_none() {
                continue;
            }
            let mut node_frames = Vec::new();
            for (i, frame) in frames.iter().enumerate() {
                let d = spec.animations.get(&frame.descriptor).unwrap();
                let cache = nodes
                    .entry(frame.descriptor)
                    .or_insert_with(|| vec![None; matrices.len()]);
                let resolution = spec
                    .metadata
                    .references
                    .resolve_cached(&d.animation, cache, reference)
                    .map_err(|e| e.to_string())?;
                update.cached_nodes += usize::from(matches!(resolution, Resolution::Cached(_)));
                node_frames.push(crate::animation_mixing::Frame {
                    animation: indices[i],
                    node: resolution.node(),
                    tick: frame.tick,
                    backup: frame.backup,
                    transition: frame.transition,
                });
            }
            matrices[reference] = match crate::animation_mixing::matrix_with_flags(
                &node_frames,
                &sources,
                epoch,
                &mut memos,
                &mut poses,
            )
            .map_err(|e| e.to_string())?
            {
                Some(matrix) => {
                    update.evaluated += 1;
                    matrix
                }
                None => {
                    update.missing_nodes += 1;
                    Matrix::identity()
                }
            };
        }
        for (reference, matrix) in matrices.iter_mut().enumerate() {
            *matrix = crate::animation_links::apply(reference as u8, *matrix, &spec.corrections)
                .map_err(|e| e.to_string())?;
        }
        self.matrices = matrices;
        self.nodes = nodes;
        for ((name, memo), pose) in names.into_iter().zip(memos).zip(poses) {
            self.mixed.insert(name.clone(), memo);
            self.mixed_poses.insert(name, pose);
        }
        self.sampled = true;
        self.sample = None;
        self.current_sample = Some(*channels);
        Ok(update)
    }
    fn single_channel(
        &self,
        channels: &crate::animation_channels::Channels,
    ) -> Result<(u8, f32), String> {
        if channels[0][0] == 254 {
            return Err("current reference primary channel absent".into());
        }
        let frames = self.frames(channels)?;
        let [frame] = frames.as_slice() else {
            return Err("current reference requires an acquired single frame".into());
        };
        if frame.backup || frame.transition != Some(0.) {
            return Err("current reference requires the unblended frame profile".into());
        }
        Ok((frame.descriptor, f32::from_bits(channels[frame.channel][1])))
    }
    /// Evaluate the actually selected ordinary channel; never choose an arbitrary
    /// clip when a mixed/procedural profile needs a different producer.
    pub fn update_current_unblended(
        &mut self,
        channels: &crate::animation_channels::Channels,
    ) -> Result<Update, String> {
        let (slot, seconds) = self.single_channel(channels)?;
        let update = self.update_unblended(slot, seconds)?;
        self.current_sample = Some(*channels);
        Ok(update)
    }
    /// The current consumer must not reuse an inspection sample from another
    /// clock or descriptor. Missing/mixed current frames are explicit errors.
    pub fn current_matrices(
        &self,
        channels: &crate::animation_channels::Channels,
    ) -> Result<&[Matrix], String> {
        if self.sampled && self.current_sample.as_ref() == Some(channels) {
            return Ok(&self.matrices);
        }
        let (slot, seconds) = self.single_channel(channels)?;
        if self.sample != Some((slot, seconds.to_bits())) {
            return Err("current reference matrices are stale or unprepared".into());
        }
        Ok(&self.matrices)
    }
    pub fn matrix(&self, reference: usize) -> Result<Matrix, &'static str> {
        if !self.sampled {
            return Err("actor reference matrices have not been updated");
        }
        if self
            .specification
            .metadata
            .references
            .names
            .get(reference)
            .and_then(Option::as_ref)
            .is_none()
        {
            return Err("actor reference is outside or undeclared");
        }
        self.matrices
            .get(reference)
            .copied()
            .ok_or("actor reference outside cache")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires GIANTS_KABUTO_ROOT and compatible metadata; shared retained ANM epoch, not gameplay"]
    fn source_kabuto_retained_node_shares_reference_epoch_cache() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_KABUTO_ROOT").unwrap());
        let source = crate::world_source::resolve(&root, "Kstory1").unwrap();
        let menu = crate::mission_selection::MissionMenu::parse(
            &std::fs::read(root.join("Bin").join(source.catalog)).unwrap(),
            u32::MAX,
            true,
        )
        .unwrap();
        let packet =
            crate::mission_loading::prepare(&root, menu.request("Kstory1", 0).unwrap()).unwrap();
        let plan = packet.instance_plan(&root, "English").unwrap();
        let specification = Arc::new(Prepared::load_registered(plan.resources(), 1).unwrap());
        let path = std::env::var_os("GIANTS_KABUTO_EXECUTABLE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| root.join("Giants.exe"));
        let cache = crate::kabuto_animation_cache::Definitions::read(&path)
            .unwrap()
            .prepare(specification.clone())
            .unwrap();
        let foreign = Arc::new(Prepared::load_registered(plan.resources(), 1).unwrap());
        let mut changed = 0;
        let mut checked = 0;
        for row in cache
            .entries()
            .iter()
            .filter(|row| row.node.is_some() && row.definition.reference >= 0)
        {
            let slot = row.definition.animation;
            let node = row.node.unwrap();
            let mut owner = Owned::new(specification.clone()).unwrap();
            let mut channels = crate::actor_context::initial_channels(None, false);
            channels[0][0] = u32::from(slot);
            owner.update_current(&channels, 41).unwrap();
            let name = specification.animations[&slot].name.to_ascii_lowercase();
            let expected = owner.mixed[&name][&node].1;
            let published = owner.matrices.clone();
            let retained = owner
                .retained_node_matrix(&specification, slot, node, row.definition.upper, 41)
                .unwrap();
            assert_eq!(retained.flags, expected.flags);
            assert_eq!(
                retained.values.map(f32::to_bits),
                expected.values.map(f32::to_bits)
            );
            assert!(
                owner
                    .retained_node_matrix(&foreign, slot, node, 0, 41)
                    .is_err()
            );
            assert!(
                owner
                    .retained_node_matrix(&specification, slot, node, 0, 0)
                    .is_err()
            );
            assert!(
                owner
                    .retained_node_matrix(&specification, slot, usize::MAX, 0, 41)
                    .is_err()
            );
            let next = owner
                .retained_node_matrix(&specification, slot, node, row.definition.upper, 42)
                .unwrap();
            changed +=
                usize::from(next.values.map(f32::to_bits) != expected.values.map(f32::to_bits));
            let fresh = crate::animation_mixing::matrix_with_flags(
                &[crate::animation_mixing::Frame {
                    animation: 0,
                    node: Some(node),
                    tick: row.definition.upper,
                    backup: false,
                    transition: Some(0.),
                }],
                &[&specification.animations[&slot].animation],
                42,
                &mut [Default::default()],
                &mut [Default::default()],
            )
            .unwrap()
            .unwrap();
            assert_eq!(next.flags, fresh.flags);
            assert_eq!(
                next.values.map(f32::to_bits),
                fresh.values.map(f32::to_bits)
            );
            assert_eq!(owner.current_sample, Some(channels));
            assert_eq!(
                owner
                    .matrices
                    .iter()
                    .map(|m| m.values.map(f32::to_bits))
                    .collect::<Vec<_>>(),
                published
                    .iter()
                    .map(|m| m.values.map(f32::to_bits))
                    .collect::<Vec<_>>()
            );
            checked += 1;
        }
        assert!(
            checked > 0 && changed > 0,
            "installed ANM control must discriminate changed epochs"
        );
        println!(
            "retained_kabuto_nodes checked={checked} changed_epochs={changed} same_epoch_reused=true current_reference_storage_unchanged=true"
        );
    }
    #[test]
    #[ignore = "Requires GIANTS_NPC_ROOT; actual state0 reference resources, declared retained cache, absent primary guard; no current-pose readiness"]
    fn source_absent_primary_reference_guard_keeps_retained_storage_unsampled() {
        let root = std::path::PathBuf::from(std::env::var_os("GIANTS_NPC_ROOT").unwrap());
        let resources =
            crate::scene_resources::SceneResources::load(&root, "w_Story2.bin", "English").unwrap();
        for class in [235, 236] {
            let specification = Arc::new(Prepared::load_registered(&resources, class).unwrap());
            let mut owner = Owned::new(specification).unwrap();
            assert_eq!(owner.matrices.len(), 1);
            // Deliberate nonzero cache input. The corresponding original-PC
            // guard control retains this same supplied matrix without writes.
            let retained = Matrix {
                flags: 0x11,
                values: [
                    2., 0., 0., 7., 0., 3., 0., 8., 0., 0., 4., 9., 0., 0., 0., 1.,
                ],
            };
            owner.matrices[0] = retained;
            let mut channels = [[0; 9]; 4];
            for channel in &mut channels {
                channel[0] = 254;
            }
            for epoch in [1, 2] {
                let update = owner.update_current(&channels, epoch).unwrap();
                assert_eq!(update, Update::default());
                assert_eq!(owner.matrices[0].flags, retained.flags);
                assert_eq!(
                    owner.matrices[0].values.map(f32::to_bits),
                    retained.values.map(f32::to_bits)
                );
                assert!(!owner.sampled());
                assert!(owner.current_matrices(&channels).is_err());
            }
            println!(
                "reference_guard_source class={class} retained_nonzero=true current_sample=false"
            );
        }
    }
}
