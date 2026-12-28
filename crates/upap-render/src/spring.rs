use crate::model::{HeadRig, NodePose};
use glam::{Mat4, Quat, Vec3};
use serde_json::Value;

const SPRING_STEP: f32 = 1.0 / 60.0;
const LEAF_TAIL: f32 = 0.07;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringJoint {
    pub node: usize,
    pub hit_radius: f32,
    pub stiffness: f32,
    pub gravity_power: f32,
    pub gravity_dir: [f32; 3],
    pub drag_force: f32,
}

impl Default for SpringJoint {
    fn default() -> Self {
        Self {
            node: 0,
            hit_radius: 0.0,
            stiffness: 1.0,
            gravity_power: 0.0,
            gravity_dir: [0.0, -1.0, 0.0],
            drag_force: 0.5,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpringChain {
    pub joints: Vec<SpringJoint>,
    pub collider_groups: Vec<usize>,
    pub center: Option<usize>,
    pub tail: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColliderShape {
    Sphere {
        offset: [f32; 3],
        radius: f32,
    },
    Capsule {
        offset: [f32; 3],
        radius: f32,
        tail: [f32; 3],
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringCollider {
    pub node: usize,
    pub shape: ColliderShape,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpringRig {
    pub declared: bool,
    pub vrm1: bool,
    pub chains: Vec<SpringChain>,
    pub colliders: Vec<SpringCollider>,
    pub collider_groups: Vec<Vec<usize>>,
}

#[derive(Debug, Clone)]
struct JointState {
    current_tail: Vec3,
    prev_tail: Vec3,
    length: f32,
    bone_axis: Vec3,
    initialized: bool,
}

#[derive(Debug, Clone)]
pub struct SpringSim {
    joints: Vec<JointState>,
    last_time: Option<f32>,
}

impl SpringSim {
    pub fn new(rig: &SpringRig) -> Self {
        let count = rig.chains.iter().map(|chain| chain.joints.len()).sum();
        Self {
            joints: vec![
                JointState {
                    current_tail: Vec3::ZERO,
                    prev_tail: Vec3::ZERO,
                    length: LEAF_TAIL,
                    bone_axis: Vec3::Y,
                    initialized: false,
                };
                count
            ],
            last_time: None,
        }
    }

    pub fn posed_globals(
        &mut self,
        nodes: &[NodePose],
        head: &HeadRig,
        angles: [f32; 3],
        rig: &SpringRig,
        constraints: &crate::constraint::ConstraintRig,
        time: f32,
    ) -> Vec<Mat4> {
        let mut locals = crate::constraint::posed_locals(nodes, head, angles, constraints);
        let mut globals = globals_from_locals(nodes, &locals);
        if rig.chains.is_empty() {
            self.last_time = Some(time);
            return globals;
        }
        let joint_count: usize = rig.chains.iter().map(|chain| chain.joints.len()).sum();
        if self.joints.len() != joint_count {
            *self = Self::new(rig);
        }
        let reset = self
            .last_time
            .map(|last| time + 1e-6 < last)
            .unwrap_or(true);
        if reset {
            self.initialize(nodes, &globals, rig);
            self.last_time = Some(time);
            return globals_from_locals(nodes, &locals);
        }
        let mut remaining = (time - self.last_time.unwrap_or(time)).max(0.0);
        self.last_time = Some(time);
        if remaining <= 1e-6 {
            self.apply_rotations(nodes, &mut locals, rig);
            return globals_from_locals(nodes, &locals);
        }
        while remaining > 1e-6 {
            let step = remaining.min(SPRING_STEP);
            self.step(nodes, &mut locals, rig, step);
            remaining -= step;
        }
        globals = globals_from_locals(nodes, &locals);
        globals
    }

    pub fn model_local_rotations(
        &mut self,
        model: &crate::model::ModelAsset,
        time: f32,
    ) -> Vec<[f32; 4]> {
        let _ = self.posed_globals(
            &model.nodes,
            &model.head,
            [0.0, 0.0, 0.0],
            &model.springs,
            &model.constraints,
            time,
        );
        let mut locals = crate::constraint::posed_locals(
            &model.nodes,
            &model.head,
            [0.0, 0.0, 0.0],
            &model.constraints,
        );
        if !model.springs.chains.is_empty() {
            self.apply_rotations(&model.nodes, &mut locals, &model.springs);
        }
        locals
            .iter()
            .map(|local| {
                let (_, rotation, _) = local.to_scale_rotation_translation();
                [rotation.x, rotation.y, rotation.z, rotation.w]
            })
            .collect()
    }

    pub fn model_world_tails(
        &mut self,
        model: &crate::model::ModelAsset,
        time: f32,
    ) -> Vec<[f32; 3]> {
        let globals = self.posed_globals(
            &model.nodes,
            &model.head,
            [0.0, 0.0, 0.0],
            &model.springs,
            &model.constraints,
            time,
        );
        let mut tails = Vec::new();
        let mut index = 0;
        for chain in &model.springs.chains {
            let center = center_matrix(chain, &globals);
            for _ in &chain.joints {
                if let Some(state) = self.joints.get(index) {
                    tails.push(tail_to_world(state.current_tail, center).to_array());
                }
                index += 1;
            }
        }
        tails
    }

    fn initialize(&mut self, nodes: &[NodePose], globals: &[Mat4], rig: &SpringRig) {
        let mut index = 0;
        for chain in &rig.chains {
            let center = center_matrix(chain, globals);
            for (joint_index, joint) in chain.joints.iter().enumerate() {
                let (tail, length, axis) = rest_tail(
                    nodes,
                    globals,
                    joint.node,
                    chain_tail(rig, chain, joint_index),
                );
                if let Some(state) = self.joints.get_mut(index) {
                    let stored = tail_to_center(tail, center);
                    state.current_tail = stored;
                    state.prev_tail = stored;
                    state.length = length;
                    state.bone_axis = axis;
                    state.initialized = true;
                }
                index += 1;
            }
        }
    }

    fn apply_rotations(&self, nodes: &[NodePose], locals: &mut [Mat4], rig: &SpringRig) {
        let mut index = 0;
        let globals = globals_from_locals(nodes, locals);
        for chain in &rig.chains {
            let center = center_matrix(chain, &globals);
            for joint in &chain.joints {
                if let Some(state) = self.joints.get(index) {
                    if state.initialized {
                        apply_tail_rotation(
                            nodes,
                            locals,
                            joint.node,
                            state,
                            tail_to_world(state.current_tail, center),
                        );
                    }
                }
                index += 1;
            }
        }
    }

    fn step(&mut self, nodes: &[NodePose], locals: &mut [Mat4], rig: &SpringRig, dt: f32) {
        let mut index = 0;
        for chain in &rig.chains {
            let mut globals = globals_from_locals(nodes, locals);
            for joint in &chain.joints {
                let Some(state) = self.joints.get_mut(index) else {
                    index += 1;
                    continue;
                };
                if !state.initialized {
                    index += 1;
                    continue;
                }
                let center = center_matrix(chain, &globals);
                let current_world = tail_to_world(state.current_tail, center);
                let prev_world = tail_to_world(state.prev_tail, center);
                let head = world_origin(&globals, joint.node);
                let parent_rot = parent_rotation(nodes, &globals, joint.node);
                let rest_local = nodes
                    .get(joint.node)
                    .map(|node| node.local)
                    .unwrap_or(Mat4::IDENTITY);
                let (_, rest_rot, _) = rest_local.to_scale_rotation_translation();
                let stiffness_dir = (parent_rot * rest_rot * state.bone_axis).normalize_or_zero();
                let inertia = (current_world - prev_world) * (1.0 - joint.drag_force);
                let stiffness = stiffness_dir * joint.stiffness * dt;
                let gravity = Vec3::from_array(joint.gravity_dir) * joint.gravity_power * dt;
                let mut next_tail = current_world + inertia + stiffness + gravity;
                let offset = next_tail - head;
                if offset.length_squared() > 1e-10 {
                    next_tail = head + offset.normalize() * state.length;
                } else {
                    next_tail = head + stiffness_dir * state.length;
                }
                next_tail = collide(rig, chain, &globals, next_tail, joint.hit_radius);
                let offset = next_tail - head;
                if offset.length_squared() > 1e-10 {
                    next_tail = head + offset.normalize() * state.length;
                }
                state.prev_tail = tail_to_center(current_world, center);
                state.current_tail = tail_to_center(next_tail, center);
                apply_tail_rotation(nodes, locals, joint.node, state, next_tail);
                globals = globals_from_locals(nodes, locals);
                index += 1;
            }
        }
    }
}

pub fn spring_rig(document: &gltf::Document) -> SpringRig {
    let Some(extensions) = document.extensions() else {
        return SpringRig::default();
    };
    if extensions.get("VRMC_vrm").is_some() {
        let mut rig = SpringRig {
            vrm1: true,
            ..SpringRig::default()
        };
        if let Some(spring) = extensions.get("VRMC_springBone") {
            rig.declared = true;
            collect_vrm1_springs(spring, &mut rig);
        }
        return rig;
    }
    if let Some(vrm) = extensions.get("VRM") {
        if let Some(secondary) = vrm.get("secondaryAnimation") {
            let mut rig = SpringRig {
                declared: true,
                ..SpringRig::default()
            };
            collect_vrm0_springs(secondary, &mut rig);
            return rig;
        }
    }
    SpringRig::default()
}

fn collect_vrm0_springs(secondary: &Value, rig: &mut SpringRig) {
    if let Some(groups) = secondary.get("colliderGroups").and_then(Value::as_array) {
        for group in groups {
            let mut indices = Vec::new();
            let node = group.get("node").and_then(Value::as_u64).unwrap_or(0) as usize;
            if let Some(colliders) = group.get("colliders").and_then(Value::as_array) {
                for collider in colliders {
                    let offset = vec3_object(collider.get("offset")).unwrap_or([0.0, 0.0, 0.0]);
                    let radius = collider
                        .get("radius")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0) as f32;
                    indices.push(rig.colliders.len());
                    rig.colliders.push(SpringCollider {
                        node,
                        shape: ColliderShape::Sphere { offset, radius },
                    });
                }
            }
            rig.collider_groups.push(indices);
        }
    }
    let Some(bones) = secondary.get("boneGroups").and_then(Value::as_array) else {
        return;
    };
    for group in bones {
        let stiffness = group
            .get("stiffiness")
            .or_else(|| group.get("stiffness"))
            .and_then(Value::as_f64)
            .unwrap_or(1.0) as f32;
        let gravity_power = group
            .get("gravityPower")
            .and_then(Value::as_f64)
            .unwrap_or(0.0) as f32;
        let gravity_dir = vec3_object(group.get("gravityDir")).unwrap_or([0.0, -1.0, 0.0]);
        let drag_force = group
            .get("dragForce")
            .and_then(Value::as_f64)
            .unwrap_or(0.5) as f32;
        let hit_radius = group
            .get("hitRadius")
            .and_then(Value::as_f64)
            .unwrap_or(0.0) as f32;
        let center = group
            .get("center")
            .and_then(Value::as_i64)
            .filter(|value| *value >= 0)
            .map(|value| value as usize);
        let collider_groups = group
            .get("colliderGroups")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_u64)
                    .map(|value| value as usize)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let Some(roots) = group.get("bones").and_then(Value::as_array) else {
            continue;
        };
        for root in roots {
            let Some(node) = root.as_u64() else {
                continue;
            };
            rig.chains.push(SpringChain {
                joints: vec![SpringJoint {
                    node: node as usize,
                    hit_radius,
                    stiffness,
                    gravity_power,
                    gravity_dir,
                    drag_force,
                }],
                collider_groups: collider_groups.clone(),
                center,
                tail: None,
            });
        }
    }
}

fn collect_vrm1_springs(spring: &Value, rig: &mut SpringRig) {
    if let Some(colliders) = spring.get("colliders").and_then(Value::as_array) {
        for collider in colliders {
            let Some(node) = collider.get("node").and_then(Value::as_u64) else {
                continue;
            };
            let shape = collider.get("shape");
            let parsed = if let Some(sphere) = shape.and_then(|value| value.get("sphere")) {
                ColliderShape::Sphere {
                    offset: vec3_array(sphere.get("offset")).unwrap_or([0.0, 0.0, 0.0]),
                    radius: sphere.get("radius").and_then(Value::as_f64).unwrap_or(0.0) as f32,
                }
            } else if let Some(capsule) = shape.and_then(|value| value.get("capsule")) {
                ColliderShape::Capsule {
                    offset: vec3_array(capsule.get("offset")).unwrap_or([0.0, 0.0, 0.0]),
                    radius: capsule.get("radius").and_then(Value::as_f64).unwrap_or(0.0) as f32,
                    tail: vec3_array(capsule.get("tail")).unwrap_or([0.0, 0.0, 0.0]),
                }
            } else {
                continue;
            };
            rig.colliders.push(SpringCollider {
                node: node as usize,
                shape: parsed,
            });
        }
    }
    if let Some(groups) = spring.get("colliderGroups").and_then(Value::as_array) {
        for group in groups {
            let indices = group
                .get("colliders")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(Value::as_u64)
                        .map(|value| value as usize)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            rig.collider_groups.push(indices);
        }
    }
    let Some(springs) = spring.get("springs").and_then(Value::as_array) else {
        return;
    };
    for spring in springs {
        let mut joints = Vec::new();
        if let Some(items) = spring.get("joints").and_then(Value::as_array) {
            for item in items {
                let Some(node) = item.get("node").and_then(Value::as_u64) else {
                    continue;
                };
                joints.push(SpringJoint {
                    node: node as usize,
                    hit_radius: item.get("hitRadius").and_then(Value::as_f64).unwrap_or(0.0) as f32,
                    stiffness: item.get("stiffness").and_then(Value::as_f64).unwrap_or(1.0) as f32,
                    gravity_power: item
                        .get("gravityPower")
                        .and_then(Value::as_f64)
                        .unwrap_or(0.0) as f32,
                    gravity_dir: vec3_array(item.get("gravityDir")).unwrap_or([0.0, -1.0, 0.0]),
                    drag_force: item.get("dragForce").and_then(Value::as_f64).unwrap_or(0.5) as f32,
                });
            }
        }
        if joints.len() < 2 {
            continue;
        }
        // VRMC_springBone 1.0: the last listed joint is only the previous joint's Tail.
        let tail = joints.pop().map(|joint| joint.node);
        let collider_groups = spring
            .get("colliderGroups")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_u64)
                    .map(|value| value as usize)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let center = spring
            .get("center")
            .and_then(Value::as_u64)
            .map(|value| value as usize);
        rig.chains.push(SpringChain {
            joints,
            collider_groups,
            center,
            tail,
        });
    }
}

pub(crate) fn rest_locals(nodes: &[NodePose], head: &HeadRig, angles: [f32; 3]) -> Vec<Mat4> {
    nodes
        .iter()
        .enumerate()
        .map(|(index, node)| node.local * head_local_rotation(head, index, angles))
        .collect()
}

fn head_local_rotation(head: &HeadRig, index: usize, angles: [f32; 3]) -> Mat4 {
    let [yaw, pitch, roll] = angles;
    let (share_yaw, share_pitch, share_roll) =
        if head.head == Some(index) && head.neck == Some(index) {
            (yaw, pitch, roll)
        } else if head.head == Some(index) {
            if head.neck.is_some() {
                (yaw * 0.65, pitch * 0.65, roll * 0.65)
            } else {
                (yaw, pitch, roll)
            }
        } else if head.neck == Some(index) {
            if head.head.is_some() {
                (yaw * 0.35, pitch * 0.35, roll * 0.35)
            } else {
                (yaw, pitch, roll)
            }
        } else {
            return Mat4::IDENTITY;
        };
    Mat4::from_rotation_z(share_roll.to_radians())
        * Mat4::from_rotation_x(share_pitch.to_radians() * 0.7)
        * Mat4::from_rotation_y(share_yaw.to_radians() * 0.7)
}

pub(crate) fn globals_from_locals(nodes: &[NodePose], locals: &[Mat4]) -> Vec<Mat4> {
    let mut globals = vec![Mat4::IDENTITY; nodes.len()];
    let mut roots = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| node.parent.is_none())
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    if roots.is_empty() {
        roots = (0..nodes.len()).collect();
    }
    for root in roots {
        pose_local(nodes, locals, root, Mat4::IDENTITY, &mut globals);
    }
    globals
}

fn pose_local(
    nodes: &[NodePose],
    locals: &[Mat4],
    index: usize,
    parent: Mat4,
    globals: &mut [Mat4],
) {
    let local = locals.get(index).copied().unwrap_or(Mat4::IDENTITY);
    let world = parent * local;
    if let Some(slot) = globals.get_mut(index) {
        *slot = world;
    }
    if let Some(node) = nodes.get(index) {
        for child in &node.children {
            pose_local(nodes, locals, *child, world, globals);
        }
    }
}

fn chain_tail(rig: &SpringRig, chain: &SpringChain, joint_index: usize) -> Option<usize> {
    if !rig.vrm1 {
        // UniVRM 0.x uses the first child, or a 7cm leaf tail when there is none.
        return None;
    }
    if let Some(next) = chain.joints.get(joint_index + 1) {
        Some(next.node)
    } else {
        chain.tail
    }
}

fn center_matrix(chain: &SpringChain, globals: &[Mat4]) -> Option<Mat4> {
    chain.center.and_then(|node| globals.get(node).copied())
}

fn tail_to_world(tail: Vec3, center: Option<Mat4>) -> Vec3 {
    center
        .map(|matrix| matrix.transform_point3(tail))
        .unwrap_or(tail)
}

fn tail_to_center(tail: Vec3, center: Option<Mat4>) -> Vec3 {
    center
        .map(|matrix| matrix.inverse().transform_point3(tail))
        .unwrap_or(tail)
}

fn rest_tail(
    nodes: &[NodePose],
    globals: &[Mat4],
    node: usize,
    explicit_tail: Option<usize>,
) -> (Vec3, f32, Vec3) {
    let head = world_origin(globals, node);
    let child = explicit_tail.or_else(|| {
        nodes
            .get(node)
            .and_then(|item| item.children.first().copied())
    });
    let tail = if let Some(child) = child {
        world_origin(globals, child)
    } else if let Some(parent) = nodes.get(node).and_then(|item| item.parent) {
        let parent_pos = world_origin(globals, parent);
        let dir = (head - parent_pos).normalize_or_zero();
        if dir.length_squared() > 1e-8 {
            head + dir * LEAF_TAIL
        } else {
            head + Vec3::Y * LEAF_TAIL
        }
    } else {
        head + Vec3::Y * LEAF_TAIL
    };
    let length = (tail - head).length().max(1e-4);
    let world_axis = (tail - head).normalize_or_zero();
    let (_, rotation, _) = globals
        .get(node)
        .copied()
        .unwrap_or(Mat4::IDENTITY)
        .to_scale_rotation_translation();
    let bone_axis = (rotation.inverse() * world_axis).normalize_or_zero();
    let bone_axis = if bone_axis.length_squared() > 1e-8 {
        bone_axis
    } else {
        Vec3::Y
    };
    (tail, length, bone_axis)
}

fn apply_tail_rotation(
    nodes: &[NodePose],
    locals: &mut [Mat4],
    node: usize,
    state: &JointState,
    world_tail: Vec3,
) {
    let globals = globals_from_locals(nodes, locals);
    let head = world_origin(&globals, node);
    let desired = (world_tail - head).normalize_or_zero();
    if desired.length_squared() < 1e-8 {
        return;
    }
    let current_world = globals.get(node).copied().unwrap_or(Mat4::IDENTITY);
    let (_, rotation, translation) = current_world.to_scale_rotation_translation();
    let current_dir = (rotation * state.bone_axis).normalize_or_zero();
    if current_dir.length_squared() < 1e-8 {
        return;
    }
    let delta = Quat::from_rotation_arc(current_dir, desired);
    let new_world = Mat4::from_rotation_translation(delta * rotation, translation);
    let parent = nodes
        .get(node)
        .and_then(|item| item.parent)
        .and_then(|index| globals.get(index).copied())
        .unwrap_or(Mat4::IDENTITY);
    if let Some(local) = locals.get_mut(node) {
        *local = parent.inverse() * new_world;
    }
}

fn collide(
    rig: &SpringRig,
    chain: &SpringChain,
    globals: &[Mat4],
    tail: Vec3,
    hit_radius: f32,
) -> Vec3 {
    let mut next = tail;
    for group in &chain.collider_groups {
        let Some(indices) = rig.collider_groups.get(*group) else {
            continue;
        };
        for index in indices {
            let Some(collider) = rig.colliders.get(*index) else {
                continue;
            };
            next = collide_one(collider, globals, next, hit_radius);
        }
    }
    next
}

fn collide_one(collider: &SpringCollider, globals: &[Mat4], tail: Vec3, hit_radius: f32) -> Vec3 {
    let world = globals
        .get(collider.node)
        .copied()
        .unwrap_or(Mat4::IDENTITY);
    match collider.shape {
        ColliderShape::Sphere { offset, radius } => {
            let center = world.transform_point3(Vec3::from_array(offset));
            push_out_sphere(tail, center, radius + hit_radius)
        }
        ColliderShape::Capsule {
            offset,
            radius,
            tail: capsule_tail,
        } => {
            let start = world.transform_point3(Vec3::from_array(offset));
            let end = world.transform_point3(Vec3::from_array(capsule_tail));
            let closest = closest_point_on_segment(tail, start, end);
            push_out_sphere(tail, closest, radius + hit_radius)
        }
    }
}

fn push_out_sphere(tail: Vec3, center: Vec3, radius: f32) -> Vec3 {
    let delta = tail - center;
    let distance = delta.length();
    if radius <= 0.0 || distance >= radius {
        return tail;
    }
    if distance <= 1e-6 {
        return center + Vec3::Y * radius;
    }
    center + delta / distance * radius
}

fn closest_point_on_segment(point: Vec3, start: Vec3, end: Vec3) -> Vec3 {
    let span = end - start;
    let length_sq = span.length_squared();
    if length_sq <= 1e-10 {
        return start;
    }
    let t = ((point - start).dot(span) / length_sq).clamp(0.0, 1.0);
    start + span * t
}

fn world_origin(globals: &[Mat4], node: usize) -> Vec3 {
    globals
        .get(node)
        .copied()
        .unwrap_or(Mat4::IDENTITY)
        .transform_point3(Vec3::ZERO)
}

fn parent_rotation(nodes: &[NodePose], globals: &[Mat4], node: usize) -> Quat {
    let parent = nodes.get(node).and_then(|item| item.parent);
    let matrix = parent
        .and_then(|index| globals.get(index).copied())
        .unwrap_or(Mat4::IDENTITY);
    matrix.to_scale_rotation_translation().1
}

fn vec3_object(value: Option<&Value>) -> Option<[f32; 3]> {
    let value = value?;
    Some([
        value.get("x").and_then(Value::as_f64).unwrap_or(0.0) as f32,
        value.get("y").and_then(Value::as_f64).unwrap_or(0.0) as f32,
        value.get("z").and_then(Value::as_f64).unwrap_or(0.0) as f32,
    ])
}

fn vec3_array(value: Option<&Value>) -> Option<[f32; 3]> {
    let items = value?.as_array()?;
    Some([
        items.first().and_then(Value::as_f64).unwrap_or(0.0) as f32,
        items.get(1).and_then(Value::as_f64).unwrap_or(0.0) as f32,
        items.get(2).and_then(Value::as_f64).unwrap_or(0.0) as f32,
    ])
}

pub fn expand_vrm0_chains(rig: &mut SpringRig, nodes: &[NodePose]) {
    if rig.vrm1 {
        return;
    }
    for chain in &mut rig.chains {
        let Some(root) = chain.joints.first().copied() else {
            continue;
        };
        let mut joints = Vec::new();
        collect_descendant_joints(nodes, root.node, root, &mut joints);
        if !joints.is_empty() {
            chain.joints = joints;
        }
    }
}

fn collect_descendant_joints(
    nodes: &[NodePose],
    node: usize,
    template: SpringJoint,
    out: &mut Vec<SpringJoint>,
) {
    out.push(SpringJoint { node, ..template });
    if let Some(item) = nodes.get(node) {
        for child in &item.children {
            collect_descendant_joints(nodes, *child, template, out);
        }
    }
}
