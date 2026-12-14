#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod animation;
mod data;
mod entities;

use crate::animation::AnimationHandle;
use crate::entities::enemy;
use animation::{AnimationList, AnimationLoadPlugin};
use bevy::asset::LoadedFolder;
use bevy::sprite::Text2dShadow;
use bevy::{asset::AssetMetaCheck, prelude::*, window::WindowTheme};
use bevy_rapier2d::prelude::*;
use data::state::GameState;
use entities::enemy::EnemySpawnPlugin;
use entities::player::PlayerPlugin;

#[derive(Resource)]
pub struct GameplayStart {
    pub camera_endpos: Vec3,
    pub player_endpos: Vec3,
    pub camera_inplace: bool,
    pub play_inplace: bool,
}

impl GameplayStart {
    pub fn can_start(&self) -> bool {
        self.camera_inplace && self.play_inplace
    }
}

impl Default for GameplayStart {
    fn default() -> Self {
        Self {
            camera_endpos: Vec3::new(350.0, 0.0, 0.0),
            player_endpos: Vec3::new(150.0, 0.0, 0.0),
            camera_inplace: false,
            play_inplace: false,
        }
    }
}

fn main() {
    App::new()
        .insert_resource(GameplayStart::default())
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Hold The Line".into(),
                        resolution: (800, 600).into(),
                        resizable: false,
                        window_theme: Some(WindowTheme::Dark),
                        enabled_buttons: bevy::window::EnabledButtons {
                            maximize: false,
                            ..default()
                        },
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
            PlayerPlugin,
            EnemySpawnPlugin,
            AnimationLoadPlugin,
        ))
        .add_plugins((
            RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(100.0),
            #[cfg(debug_assertions)]
            RapierDebugRenderPlugin::default(),
        ))
        .init_state::<GameState>()
        .add_systems(Startup, setup)
        .add_systems(Update, check_loaded.run_if(in_state(GameState::Loading)))
        .add_systems(
            Update,
            (main_menu_input).run_if(in_state(GameState::MainMenu)),
        )
        .add_systems(OnExit(GameState::MainMenu), remove_text)
        .add_systems(
            Update,
            transition_to_gameplay.run_if(in_state(GameState::TransitionToGamePlay)),
        )
        .add_systems(OnEnter(GameState::GameOver), remove_enemies)
        .run();
}

#[derive(Resource, Default)]
struct SpriteFolder(Handle<LoadedFolder>);

fn check_loaded(
    mut next_state: ResMut<NextState<GameState>>,
    game_state: Res<State<GameState>>,
    sprite_folder: Res<SpriteFolder>,
    mut events: MessageReader<AssetEvent<LoadedFolder>>,
) {
    for event in events.read() {
        if event.is_loaded_with_dependencies(&sprite_folder.0) {
            next_state.set(game_state.transition());
        }
    }
}

fn remove_text(mut commands: Commands, query: Query<Entity, With<Text>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(SpriteFolder(asset_server.load_folder("sprites")));
    let animation_list = AnimationHandle(asset_server.load("sprites/list.animinfo.json"));
    commands.insert_resource(animation_list);

    commands.spawn((
        Camera2d,
        Transform::from_translation(Vec3::new(-350.0, 0.0, 100.0)),
    ));

    let font = asset_server.load("fonts/plop.ttf");
    let text_font = TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(99.0),
        ..default()
    };

    commands.spawn((
        Text2d::new("Hold The Line"),
        text_font.clone(),
        TextLayout::justify(Justify::Center),
        TextColor(Color::linear_rgb(1.0, 1.0, 0.0)),
        Transform::from_translation(Vec3::new(-350.0, 200.0, 0.0)),
    ));

    commands.spawn(Sprite::from_image(asset_server.load("sprites/map/map.png")));
}

fn remove_enemies(mut commands: Commands, query: Query<Entity, With<enemy::Enemy>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

fn transition_to_gameplay(
    time: Res<Time>,
    state: Res<State<GameState>>,
    list: Res<AnimationList>,
    mut gameplay_start: ResMut<GameplayStart>,
    mut next_state: ResMut<NextState<GameState>>,
    mut camera: Query<(&Camera2d, &mut Transform)>,
) {
    if !gameplay_start.camera_inplace {
        for (_, mut transform) in camera.iter_mut() {
            transform.translation.x += 200.0 * time.delta_secs();
            if transform.translation.x >= gameplay_start.camera_endpos.x {
                gameplay_start.camera_inplace = true;
            }
        }
    }
    if gameplay_start.can_start() && list.is_loaded() {
        next_state.set(state.transition());
    }
}

fn main_menu_input(
    input: Res<ButtonInput<KeyCode>>,
    game_state: Res<State<GameState>>,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    if input.pressed(KeyCode::Space) {
        next_game_state.set(game_state.transition());
    }
}
