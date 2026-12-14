use crate::data::state::GameState;
use bevy::prelude::*;
use bevy_common_assets::json::JsonAssetPlugin;
use serde::Deserialize;
use std::{collections::HashMap, time::Duration};

pub struct AnimationLoadPlugin;

#[allow(dead_code)]
#[derive(Asset, TypePath, Debug, Deserialize, Default)]
pub struct TilesetData {
    pub width: i32,
    pub height: i32,
    pub padding_x: i32,
    pub padding_y: i32,
}

#[allow(dead_code)]
#[derive(Asset, TypePath, Debug, Deserialize, Default)]
pub struct EnemyAnimationEntry {
    pub name: String,
    pub anim_names: Vec<String>,
    pub height: f32,
}

#[allow(dead_code)]
#[derive(Asset, TypePath, Debug, Deserialize, Default)]
pub struct PlayerAnimationEntry {
    pub name: String,
    pub anim_names: Vec<String>,
}

#[allow(dead_code)]
#[derive(Asset, TypePath, Debug, Deserialize, Default)]
pub struct AnimationListAsset {
    pub tileset: TilesetData,
    pub enemies: Vec<EnemyAnimationEntry>,
    pub player: PlayerAnimationEntry,
}

#[derive(Resource, Default)]
pub struct AnimationHandle(pub Handle<AnimationListAsset>);

#[allow(dead_code)]
#[derive(Default, Clone, Copy, PartialEq)]
pub enum AnimState {
    #[default]
    Walking,
    Idle,
    Hurting,
    Dying,
    Flashing,
    Dead,
}

impl AnimState {
    pub fn should_anim(&self) -> bool {
        match self {
            AnimState::Walking => true,
            AnimState::Idle => true,
            AnimState::Dying => true,
            AnimState::Hurting => true,
            AnimState::Flashing => false,
            AnimState::Dead => false,
        }
    }

    pub fn is_dying(&self) -> bool {
        matches!(
            self,
            AnimState::Dying | AnimState::Dead | AnimState::Flashing
        )
    }
}

impl std::fmt::Display for AnimState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                AnimState::Walking => "walk".to_string(),
                AnimState::Idle => "idle".to_string(),
                AnimState::Dying => "die".to_string(),
                AnimState::Hurting => "hurt".to_string(),
                AnimState::Flashing => "flash".to_string(),
                AnimState::Dead => "dead".to_string(),
            }
        )
    }
}

#[derive(Component)]
pub struct AnimationComponent {
    pub first: usize,
    pub last: usize,
    pub timer: Timer,
    pub dying_timer: Timer,
    pub flashing_timer: Timer,
    pub max_flashes: usize,
    pub flash_count: usize,
    pub state: AnimState,
}

impl AnimationComponent {
    pub fn new(state: AnimState) -> Self {
        Self {
            state,
            ..Default::default()
        }
    }
}

impl Default for AnimationComponent {
    fn default() -> Self {
        Self {
            first: 0,
            last: 3,
            timer: Timer::new(Duration::from_secs_f32(0.1), TimerMode::Repeating),
            dying_timer: Timer::new(Duration::from_secs_f32(0.5), TimerMode::Once),
            flashing_timer: Timer::new(Duration::from_secs_f32(0.2), TimerMode::Repeating),
            max_flashes: 6,
            flash_count: 0,
            state: AnimState::default(),
        }
    }
}

#[derive(Resource, Default)]
pub struct EnemyAnimations {
    pub enemies: HashMap<String, HashMap<String, Sprite>>,
}

#[derive(Resource, Default)]
pub struct PlayerAnimation {
    pub loaded: bool,
    pub anims: HashMap<String, Sprite>,
}

impl Plugin for AnimationLoadPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(JsonAssetPlugin::<AnimationListAsset>::new(&[
            "animinfo.json",
        ]))
        .init_resource::<EnemyAnimations>()
        .init_resource::<PlayerAnimation>()
        .add_systems(
            Update,
            (animate_sprite, flash_sprite).run_if(not(in_state(GameState::Pause))),
        );
    }
}

fn animate_sprite(time: Res<Time>, mut query: Query<(&mut Sprite, &mut AnimationComponent)>) {
    for (mut sprite, mut anim) in &mut query {
        if anim.state.should_anim()
            && let Some(atlas) = &mut sprite.texture_atlas
        {
            if anim.state == AnimState::Dying && atlas.index == anim.last {
                anim.dying_timer.tick(time.delta());
                if anim.dying_timer.just_finished() {
                    anim.state = AnimState::Flashing;
                }
                continue;
            }
            anim.timer.tick(time.delta());
            if anim.timer.just_finished() {
                atlas.index = if atlas.index == anim.last {
                    anim.first
                } else {
                    atlas.index + 1
                };
            }
        }
    }
}

fn flash_sprite(time: Res<Time>, mut query: Query<(&mut AnimationComponent, &mut Visibility)>) {
    for (mut anim, mut visible) in &mut query {
        if anim.state == AnimState::Flashing {
            anim.flashing_timer.tick(time.delta());
            if anim.flashing_timer.just_finished() {
                anim.flash_count += 1;
                match *visible {
                    Visibility::Visible => *visible = Visibility::Hidden,
                    Visibility::Hidden => *visible = Visibility::Visible,
                    Visibility::Inherited => *visible = Visibility::Hidden,
                }
                if anim.flash_count >= anim.max_flashes {
                    anim.state = AnimState::Dead;
                }
            }
        }
    }
}
