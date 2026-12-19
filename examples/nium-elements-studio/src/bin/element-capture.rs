#![forbid(unsafe_code)]
//! Render 100 individual Nium recipes on one GPU and write PNGs on a worker thread.

use std::io;
use std::path::PathBuf;
use std::sync::mpsc;

use nium::tooling::{HeadlessStepperConfig, RgbaFrame};
use nium::{App, AppSpec, Cx, El, TextStyle, col, row, text};
use nium_elements::PreviewValues;
use nium_elements_studio::{capture_relative_path, capture_selection};
use nium_kit_core::{NiumTheme, kit};
use nium_kit_feedback::Badge;

const CAPTURE_WIDTH: f32 = 760.0;
const CAPTURE_HEIGHT: f32 = 720.0;

#[derive(Default)]
struct CaptureState {
    index: usize,
    values: PreviewValues,
}

fn view(state: &CaptureState, _: &mut Cx<CaptureState>) -> El {
    let kit = kit(NiumTheme::dark());
    let recipe = &nium_elements::catalog()[state.index];
    let preview = recipe.preview_with_values(&kit, &state.values, |_: &mut CaptureState, _| {});
    col()
        .key("capture/root")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .padding(24.0)
        .gap(12.0)
        .fill(kit.c.page)
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .gap(16.0)
                .center_y()
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(5.0)
                        .child(
                            text(recipe.name())
                                .font(TextStyle {
                                    size: 24.0,
                                    line_height: 30.0,
                                    weight: 600.0,
                                    ..kit.ty.body_medium
                                })
                                .color(kit.c.text_base)
                                .wrap(),
                        )
                        .child(
                            text(recipe.summary())
                                .font(kit.ty.small)
                                .color(kit.c.text_muted)
                                .wrap(),
                        ),
                )
                .child(
                    Badge::new(recipe.family().as_str())
                        .variant(nium_kit_feedback::BadgeVariant::Accent)
                        .build(&kit),
                ),
        )
        .child(
            col()
                .key("capture/preview")
                .grow(1.0)
                .min_w(0.0)
                .min_h(0.0)
                .padding(20.0)
                .center()
                .fill(kit.c.bg_base)
                .border(1.0, kit.c.border_base)
                .radius(16.0)
                .child(preview.max_w(680.0)),
        )
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .gap(12.0)
                .center_y()
                .child(
                    text(recipe.id())
                        .font(kit.ty.mono)
                        .color(kit.c.text_muted)
                        .wrap()
                        .grow(1.0)
                        .min_w(0.0),
                )
                .child(
                    text(format!("{:03}", recipe.number()))
                        .font(kit.ty.small)
                        .color(kit.c.text_muted),
                ),
        )
}

struct CaptureJob {
    path: PathBuf,
    frame: RgbaFrame,
}

fn write_frames(receiver: mpsc::Receiver<CaptureJob>) -> io::Result<usize> {
    let mut written = 0;
    for job in receiver {
        nium::render::write_png(
            &job.path,
            job.frame.width,
            job.frame.height,
            &job.frame.bytes,
        )?;
        written += 1;
    }
    Ok(written)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let selection = capture_selection();
    let output = PathBuf::from("captures/nium-elements-100");
    std::fs::create_dir_all(output.join("elements"))?;
    let (sender, receiver) = mpsc::sync_channel::<CaptureJob>(2);
    let writer = std::thread::spawn(move || write_frames(receiver));

    let app = App::new(AppSpec::new(
        "Nium Elements 100",
        (CAPTURE_WIDTH, CAPTURE_HEIGHT),
        CaptureState::default,
        view,
    ))
    .strict_keys(true);
    let config = HeadlessStepperConfig::default()
        .size(CAPTURE_WIDTH, CAPTURE_HEIGHT)
        .scale(1.0)
        .gpu_timestamps(false);
    let mut stepper = app.headless_stepper(config).map_err(io::Error::other)?;

    for (position, recipe) in selection.iter().enumerate() {
        if position > 0 {
            let index = recipe.number() - 1;
            stepper.update(|state, _| state.index = index);
        }
        stepper.step_frame().map_err(io::Error::other)?;
        let overflow = stepper.runtime().overflow_warnings();
        if !overflow.is_empty() {
            return Err(io::Error::other(format!(
                "layout overflow in {}: {overflow:?}",
                recipe.id()
            ))
            .into());
        }
        let duplicates = stepper.runtime().duplicate_keys();
        if !duplicates.is_empty() {
            return Err(io::Error::other(format!(
                "duplicate keys in {}: {duplicates:?}",
                recipe.id()
            ))
            .into());
        }
        let frame = stepper.read_rgba_buffer().map_err(io::Error::other)?;
        if frame.bytes.len() != frame.expected_byte_len() {
            return Err(
                io::Error::other(format!("invalid RGBA length for {}", recipe.id())).into(),
            );
        }
        sender.send(CaptureJob {
            path: PathBuf::from(capture_relative_path(position)),
            frame,
        })?;
        if (position + 1) % 10 == 0 {
            println!("Rendered {}/100 recipes", position + 1);
        }
    }
    drop(sender);
    let written = writer
        .join()
        .map_err(|_| io::Error::other("PNG writer panicked"))??;
    stepper.finish().map_err(io::Error::other)?;
    if written != selection.len() {
        return Err(io::Error::other(format!(
            "wrote {written} images, expected {}",
            selection.len()
        ))
        .into());
    }

    let mut manifest = String::from("[\n");
    for (position, recipe) in selection.iter().enumerate() {
        manifest.push_str(&format!(
            "  {{\"ordinal\":{},\"id\":{:?},\"family\":{:?},\"path\":{:?}}}{}\n",
            position + 1,
            recipe.id(),
            recipe.family().as_str(),
            capture_relative_path(position),
            if position + 1 == selection.len() {
                ""
            } else {
                ","
            },
        ));
    }
    manifest.push_str("]\n");
    std::fs::write(output.join("manifest.json"), manifest)?;
    println!("Saved {written} individual native PNG captures");
    Ok(())
}
