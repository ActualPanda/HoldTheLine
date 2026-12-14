use std::time::Duration;

use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

use crate::{
    GameplayStart,
    animation::{
        AnimState, AnimationComponent, AnimationHandle, AnimationListAsset, PlayerAnimation,
    },
    data::state::GameState,
};

#[derive(Resource)]
struct PlayerData {
    max_health: i32,
    health: i32,
    timer: Timer,
}

impl Default for PlayerData {
    fn default() -> Self {
        Self {
            max_health: 10,
            health: 10,
            timer: Timer::new(Duration::from_secs_f32(2.0), TimerMode::Repeating),
        }
    }
}

#[derive(Component)]
enum PlayerDirection {
    Up,
    Down,
    None,
}

#[derive(Resource, Default)]
struct PlayerLoaded {
    pub loaded: bool,
}

#[derive(Resource)]
struct PlayerAttackTimer {
    pub timer: Timer,
    pub attacked: bool,
}

impl Default for PlayerAttackTimer {
    fn default() -> Self {
        Self {
            timer: Timer::new(Duration::from_secs_f32(0.8), TimerMode::Once),
            attacked: false,
        }
    }
}

#[derive(Component)]
struct PlayerAttack {
    pub health: i32,
}

impl Default for PlayerAttack {
    fn default() -> Self {
        Self { health: 10 }
    }
}

#[derive(Resource, Default)]
pub struct PlayerAttackSprite(Handle<Image>);

pub struct PlayerPlugin;

#[derive(Resource)]
pub struct PlayerPhysicsAttached(bool);

#[derive(Resource, Default)]
pub struct GameStats {
    /// TODO: add villagers save modifer
    pub _villagers_saved: i32,
    pub villagers_lost: i32,
    pub entites_spawned: i32,
}

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerLoaded>()
            .insert_resource(PlayerAttackTimer::default())
            .insert_resource(PlayerPhysicsAttached(false))
            .insert_resource(GameStats::default())
            .insert_resource(PlayerData::default())
            .add_systems(
                Update,
                (load_player_animations, setup).run_if(in_state(GameState::Loading)),
            )
            .add_systems(OnEnter(GameState::GamePlay), spawn_text)
            .add_systems(
                Update,
                slide_in_player.run_if(in_state(GameState::TransitionToGamePlay)),
            )
            .add_systems(Update, add_collisions.run_if(in_state(GameState::GamePlay)))
            .add_systems(
                Update,
                (
                    move_player,
                    handle_input,
                    change_player_anim,
                    update_attack,
                    tick_attack_timer,
                    react_to_player_attack_collision,
                    react_to_player_collision,
                    update_text,
                )
                    .run_if(in_state(GameState::GamePlay)),
            )
            .add_systems(Update, player_dies.run_if(in_state(GameState::GameOver)));
    }
}

#[derive(Component, Default)]
struct EntitiesText;

fn spawn_text(
    mut _commands: Commands,
    _asset_server: Res<AssetServer>,
    _player_data: Res<PlayerData>,
) {
    // commands.spawn((
    //     TextBundle {
    //         text: Text::from_sections([
    //             TextSection {
    //                 value: format!("Entities Spawned: {}", 0),
    //                 style: TextStyle {
    //                     font: asset_server.load("fonts/plop.ttf"),
    //                     font_size: 25.0,
    //                     color: Color::WHITE,
    //                 },
    //             },
    //             TextSection {
    //                 value: format!("Player Life: {}", player_data.health),
    //                 style: TextStyle {
    //                     font: asset_server.load("fonts/plop.ttf"),
    //                     font_size: 25.0,
    //                     color: Color::WHITE,
    //                 },
    //             },
    //         ]),
    //         ..default()
    //     },
    //     EntitiesText,
    // ));
}

fn update_text(
    _asset_server: Res<AssetServer>,
    _player_data: Res<PlayerData>,
    mut _query: Query<(&mut Text, &EntitiesText)>,
) {
    // for (mut text, _) in &mut query {
    //     *text = Text::from_sections([
    //         TextSection {
    //             value: format!("Entities Spawned: {}", 0),
    //             style: TextStyle {
    //                 font: asset_server.load("fonts/plop.ttf"),
    //                 font_size: 25.0,
    //                 color: Color::WHITE,
    //             },
    //         },
    //         TextSection {
    //             value: format!("Player Life: {}", player_data.health),
    //             style: TextStyle {
    //                 font: asset_server.load("fonts/plop.ttf"),
    //                 font_size: 25.0,
    //                 color: Color::WHITE,
    //             },
    //         },
    //     ]);
    // }
}

fn player_dies(
    mut command: Commands,
    player_anim: Res<PlayerAnimation>,
    mut player: Query<(
        Entity,
        &mut Sprite,
        &mut AnimationComponent,
        &PlayerDirection,
    )>,
) {
    if let Ok((entity, mut sprite, mut anim, _)) = player.single_mut() {
        if matches!(anim.state, AnimState::Walking | AnimState::Idle) {
            if let Some(atlas) = &mut sprite.texture_atlas {
                anim.state = AnimState::Dying;
                atlas.index = 0;
                *sprite = player_anim
                    .anims
                    .get(&anim.state.to_string())
                    .unwrap()
                    .clone();
            }
        } else if matches!(anim.state, AnimState::Dead) {
            command.entity(entity).despawn();
        }
    }
}

fn setup(
    mut commands: Commands,
    mut player_loaded: ResMut<PlayerLoaded>,
    player_anim: Res<PlayerAnimation>,
    asset_server: Res<AssetServer>,
) {
    if player_loaded.loaded || !player_anim.loaded {
        return;
    }
    commands.spawn((
        player_anim
            .anims
            .get(&AnimState::Idle.to_string())
            .unwrap()
            .clone(),
        Transform::from_translation(Vec3::new(-350.0f32, 40.0f32, 0.0f32))
            .with_scale(Vec3::splat(2.0)),
        AnimationComponent::new(AnimState::Idle),
        PlayerDirection::None,
    ));
    commands.spawn(PlayerAttackSprite(
        asset_server.load("sprites/other/player_attack.png"),
    ));
    player_loaded.loaded = true;
}

fn add_collisions(
    mut commands: Commands,
    mut attached: ResMut<PlayerPhysicsAttached>,
    player: Query<Entity, With<PlayerDirection>>,
) {
    if !attached.0 {
        if let Ok(entity) = player.single() {
            commands.entity(entity).insert((
                RigidBody::KinematicPositionBased,
                Collider::cuboid(6.0, 7.0),
                Sensor,
                ActiveCollisionTypes::default() | ActiveCollisionTypes::KINEMATIC_KINEMATIC,
                ActiveEvents::COLLISION_EVENTS,
                CollisionGroups::new(Group::GROUP_2, Group::GROUP_1),
            ));
        }
        attached.0 = true;
    }
}

fn slide_in_player(
    time: Res<Time>,
    mut gameplay_start: ResMut<GameplayStart>,
    player_anim: Res<PlayerAnimation>,
    mut player: Query<(
        &PlayerDirection,
        &mut Transform,
        &mut Sprite,
        &mut AnimationComponent,
    )>,
) {
    if !gameplay_start.play_inplace || !player_anim.loaded {
        if let Ok((_, mut player_transform, mut sprite, mut anim)) = player.single_mut() {
            if anim.state == AnimState::Idle {
                anim.state = AnimState::Walking;
                *sprite = player_anim
                    .anims
                    .get(&anim.state.to_string())
                    .unwrap()
                    .clone();
            }
            player_transform.translation.x += 200.0 * time.delta_secs();
            if player_transform.translation.x >= gameplay_start.player_endpos.x {
                gameplay_start.play_inplace = true;
                anim.state = AnimState::Idle;
                *sprite = player_anim
                    .anims
                    .get(&anim.state.to_string())
                    .unwrap()
                    .clone();
            }
        }
    }
}

fn move_player(
    time: Res<Time>,
    mut player_data: ResMut<PlayerData>,
    mut player_pos: Query<(&PlayerDirection, &mut Transform)>,
) {
    if let Ok((dir, mut transform)) = player_pos.single_mut() {
        match *dir {
            PlayerDirection::Up => transform.translation.y += 250.0 * time.delta_secs(),
            PlayerDirection::Down => transform.translation.y -= 250.0 * time.delta_secs(),
            _ => {}
        }
        player_data.timer.tick(time.delta());
        if player_data.timer.just_finished() {
            player_data.health = (player_data.health + 1).min(player_data.max_health);
        }
    }
}

fn change_player_anim(
    player_anim: Res<PlayerAnimation>,
    mut player: Query<(&PlayerDirection, &mut Sprite, &mut AnimationComponent)>,
) {
    if !player_anim.loaded {
        return;
    }
    if let Ok((dir, mut sprite, mut anim)) = player.single_mut() {
        if let Some(atlas) = &mut sprite.texture_atlas {
            if atlas.index == anim.last {
                match *dir {
                    PlayerDirection::Up | PlayerDirection::Down => {
                        anim.state = AnimState::Walking;
                        *sprite = player_anim
                            .anims
                            .get(&anim.state.to_string())
                            .unwrap()
                            .clone();
                    }
                    _ => {
                        anim.state = AnimState::Idle;
                        *sprite = player_anim
                            .anims
                            .get(&anim.state.to_string())
                            .unwrap()
                            .clone();
                    }
                }
            }
        }
    }
}

fn tick_attack_timer(time: Res<Time>, mut timer: ResMut<PlayerAttackTimer>) {
    timer.timer.tick(time.delta());
    if timer.timer.just_finished() {
        timer.attacked = false;
    }
}

fn handle_input(
    mut commands: Commands,
    input: Res<ButtonInput<KeyCode>>,
    player_attack: Res<PlayerAttackSprite>,
    mut player_attack_timer: ResMut<PlayerAttackTimer>,
    mut player: Query<(&mut PlayerDirection, &Transform)>,
) {
    if let Ok((mut dir, transform)) = player.single_mut() {
        if input.pressed(KeyCode::KeyW) {
            *dir = PlayerDirection::Up
        } else if input.pressed(KeyCode::KeyS) {
            *dir = PlayerDirection::Down
        } else {
            *dir = PlayerDirection::None
        }

        if input.pressed(KeyCode::Space) && !player_attack_timer.attacked {
            player_attack_timer.attacked = true;
            player_attack_timer.timer.reset();
            commands.spawn((
                Sprite::from_image(player_attack.0.clone()),
                Transform::from_translation(Vec3::new(
                    transform.translation.x + 5.0,
                    transform.translation.y,
                    0.0,
                )),
                Visibility::Visible,
                PlayerAttack::default(),
                RigidBody::KinematicPositionBased,
                Collider::capsule_y(10.0, 6.0),
                Sensor,
                ActiveEvents::COLLISION_EVENTS,
                ActiveCollisionTypes::default() | ActiveCollisionTypes::KINEMATIC_KINEMATIC,
                CollisionGroups::new(Group::GROUP_2, Group::GROUP_1),
            ));
        }
    }
}

fn update_attack(
    mut commands: Commands,
    time: Res<Time>,
    start: Res<GameplayStart>,
    mut query: Query<(Entity, &mut Transform, &PlayerAttack)>,
) {
    for (entity, mut transform, _) in &mut query {
        transform.scale = transform
            .scale
            .lerp(Vec3::splat(2.0), time.delta_secs() * 2.0);

        transform.translation.x += 150.0 * time.delta_secs();
        if transform.translation.x > start.camera_endpos.x + 450.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn react_to_player_attack_collision(
    mut commands: Commands,
    mut collision_events: MessageReader<CollisionEvent>,
    mut query: Query<(Entity, &mut PlayerAttack)>,
) {
    for event in collision_events.read() {
        if let CollisionEvent::Started(a, b, flags) = event {
            if flags.bits() & 0b01 == 0b01 {
                let attack = if let Ok(result) = query.get_mut(*a) {
                    Ok(result)
                } else if let Ok(result) = query.get_mut(*b) {
                    Ok(result)
                } else {
                    Err(())
                };
                if let Ok((entity, mut attack)) = attack {
                    attack.health -= 1;
                    if attack.health <= 0 {
                        commands.entity(entity).despawn();
                    }
                }
            }
        }
    }
}

fn react_to_player_collision(
    mut collision_events: MessageReader<CollisionEvent>,
    mut next_state: ResMut<NextState<GameState>>,
    mut player_data: ResMut<PlayerData>,
    mut query: Query<(Entity, &PlayerDirection)>,
) {
    for event in collision_events.read() {
        if let CollisionEvent::Started(a, b, flags) = event {
            if flags.bits() & 0b01 == 0b01 {
                let player = if let Ok(result) = query.get_mut(*a) {
                    Ok(result)
                } else if let Ok(result) = query.get_mut(*b) {
                    Ok(result)
                } else {
                    Err(())
                };
                if let Ok((_, _)) = player {
                    player_data.health -= 1;
                    player_data.timer.reset();
                    if player_data.health <= 0 {
                        next_state.set(GameState::GameOver);
                    }
                }
            }
        }
    }
}

fn load_player_animations(
    anim_assets: Res<AnimationHandle>,
    anim_data: Res<Assets<AnimationListAsset>>,
    mut texture_atlases: ResMut<Assets<TextureAtlasLayout>>,
    mut player_anim: ResMut<PlayerAnimation>,
    asset_server: Res<AssetServer>,
) {
    let anim_list = anim_data.get(anim_assets.0.id()).unwrap();
    let player = &anim_list.player;
    for name in player.anim_names.iter() {
        let image_handle: Handle<Image> =
            asset_server.load(format!("sprites/player/hero_{0}.png", name));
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

        player_anim.anims.insert(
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
    player_anim.loaded = true;
}
