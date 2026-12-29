#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod album;
mod app;
mod catalog;
mod effects;
mod gfx;
mod library;
mod model;
mod pack;
mod physics;
mod theme;
mod ui;
#[cfg(test)]
mod workflows;

fn main() {
    app::run();
}
