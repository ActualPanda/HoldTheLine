use std::{collections::HashMap, time::Duration};

use bevy::prelude::*;
use bevy_rapier2d::prelude::*;
use rand::prelude::*;

use crate::{
    GameplayStart,
    animation::{
        AnimState, AnimationComponent, AnimationHandle, AnimationListAsset, EnemyAnimations,
    },
    data::state::GameState,
    entities::player::GameStats,
};

pub struct EnemySpawnPlugin;

#[derive(Component)]
pub struct Enemy {
    pub name: String,
    speed: f32,
}

impl Enemy {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            speed: 75.0,
        }
    }
}

#[derive(Resource)]
struct EnemySpawnData {
    curr_spawned: i32,
    timer: Timer,
}

impl Default for EnemySpawnData {
    fn default() -> Self {
        Self {
            curr_spawned: 0,
            timer: Timer::new(Duration::from_secs_f32(0.1), TimerMode::Repeating),
        }
    }
}

impl Plugin for EnemySpawnPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(EnemySpawnData::default())
            .add_systems(
                Update,
                (
                    move_enemies,
                    spawn_enemy,
                    remove_enemies,
                    react_to_collision,
                )
                    .run_if(in_state(GameState::GamePlay)),
            )
            .add_systems(
                Update,
                load_enemy_animations.run_if(in_state(GameState::Loading)),
            );
    }
}

fn spawn_enemy(
    time: Res<Time>,
    mut commands: Commands,
    mut spawn_data: ResMut<EnemySpawnData>,
    mut status: ResMut<GameStats>,
    gameplay_start: Res<GameplayStart>,
    enemy_anims: Res<EnemyAnimations>,
) {
    spawn_data.timer.tick(time.delta());
    if spawn_data.timer.just_finished() {
        let mut rng = rand::rng();
        let enemy_name = enemy_anims.enemies.keys().choose(&mut rng).unwrap();
        let anim = enemy_anims.enemies.get(enemy_name).unwrap();
        let sprite = anim.get(&AnimState::Walking.to_string()).unwrap();
        commands.spawn((
            sprite.clone(),
            Transform::from_translation(Vec3::new(
                gameplay_start.camera_endpos.x + 450.0,
                rng.random_range(-250.0..250.0),
                0.,
            ))
            .with_scale(Vec3::splat(2.0)),
            AnimationComponent::default(),
            Enemy::new(enemy_name),
            RigidBody::KinematicPositionBased,
            Collider::cuboid(6.0, 7.0),
            Sensor,
            ActiveCollisionTypes::default() | ActiveCollisionTypes::KINEMATIC_KINEMATIC,
            ActiveEvents::COLLISION_EVENTS,
            CollisionGroups::new(Group::GROUP_1, Group::GROUP_2),
        ));
        spawn_data.curr_spawned += 1;
        status.entites_spawned += 1;
    }
}

fn move_enemies(
    mut commands: Commands,
    time: Res<Time>,
    camerapos: Res<GameplayStart>,
    mut stats: ResMut<GameStats>,
    mut enemies: Query<(Entity, &Enemy, &mut Transform, &AnimationComponent)>,
) {
    for (entity, enemy, mut transform, anim) in enemies.iter_mut() {
        if anim.state == AnimState::Walking {
            transform.translation.x -= enemy.speed * time.delta_secs();
            if transform.translation.x <= camerapos.camera_endpos.x - 450.0 {
                commands.entity(entity).despawn();
                stats.villagers_lost += 1;
            }
        }
    }
}

fn remove_enemies(
    mut commands: Commands,
    enemies: Query<(Entity, &AnimationComponent)>,
    mut spawn_data: ResMut<EnemySpawnData>,
) {
    for (entity, data) in enemies.iter() {
        if data.state == AnimState::Dead {
            commands.entity(entity).despawn();
            spawn_data.curr_spawned -= 1;
        }
    }
}

fn react_to_collision(
    mut commands: Commands,
    mut collision_events: MessageReader<CollisionEvent>,
    anims: Res<EnemyAnimations>,
    mut query: Query<(Entity, &Enemy, &mut Sprite, &mut AnimationComponent)>,
) {
    for event in collision_events.read() {
        if let CollisionEvent::Started(a, b, flags) = event {
            if flags.bits() & 0b01 == 0b01 {
                // player attack enemy
                let enemy = if let Ok(result) = query.get_mut(*a) {
                    Ok(result)
                } else if let Ok(result) = query.get_mut(*b) {
                    Ok(result)
                } else {
                    Err(())
                };
                if let Ok((entity, enemy, mut sprite, mut anim)) = enemy {
                    if let Some(atlas) = &mut sprite.texture_atlas {
                        if !anim.state.is_dying() {
                            anim.state = AnimState::Dying;
                            atlas.index = 0;
                            *sprite = anims
                                .enemies
                                .get(&enemy.name)
                                .unwrap()
                                .get(&AnimState::Dying.to_string())
                                .unwrap()
                                .clone();
                            commands
                                .entity(entity)
                                .remove::<Collider>()
                                .remove::<ActiveCollisionTypes>()
                                .remove::<ActiveEvents>()
                                .remove::<CollisionGroups>();
                        }
                    }
                }
            }
        }
    }
}

fn load_enemy_animations(
    anim_assets: Res<AnimationHandle>,
    anim_data: Res<Assets<AnimationListAsset>>,
    asset_server: Res<AssetServer>,
    mut texture_atlases: ResMut<Assets<TextureAtlasLayout>>,
    mut enemy_anims: ResMut<EnemyAnimations>,
) {
    let anim_list = anim_data.get(anim_assets.0.id()).unwrap();
    let mut anim_map: HashMap<String, HashMap<String, Sprite>> = HashMap::new();
    for enemy in anim_list.enemies.iter() {
        let mut image_handles: HashMap<String, Sprite> = HashMap::new();
        for name in enemy.anim_names.iter() {
            let image_handle: Handle<Image> =
                asset_server.load(format!("sprites/enemies/{0}_{1}.png", enemy.name, name));
            let layout = TextureAtlasLayout::from_grid(
                UVec2::new(
                    anim_list.tileset.width as u32,
                    anim_list.tileset.height as u32,
                ),
                4,
                1,
                Some(UVec2::new(
                    anim_list.tileset.padding_y as u32,
                    anim_list.tileset.padding_x as u32,
                )),
                None,
            );
            let texture_atlas_layout = texture_atlases.add(layout);

            image_handles.insert(
                name.clone(),
                Sprite {
                    image: image_handle.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: texture_atlas_layout.clone(),
                        index: 1,
                    }),
                    ..default()
                },
            );
        }
        anim_map.insert(enemy.name.clone(), image_handles);
    }
    enemy_anims.enemies = anim_map;
}
