pub(crate) mod block_contact;
pub(crate) use collision::{block_collides, calculate_paddle_bounce_velocity, damage_block};
mod collision;
mod movement;

pub use collision::{
    destroy_block, handle_beer_fountain_collision, handle_block_collision, handle_paddle_collision,
    handle_side_collision, handle_top_collision, release_sticky_balls, update_lava_lamp,
};
pub use movement::{
    check_ball_out_of_bounds, increase_speed, update_ball_position, update_ball_previous_position,
    update_falling_power_ups_position, update_held_ball_positions, update_player_position,
};
