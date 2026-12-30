//! A painting that the tests of both crates paint. It only knows the name `accent_paintr`.

use accent_paintr::prelude::*;

#[derive(Choice, Debug, Copy, Clone, PartialEq)]
pub enum Light {
    Dusk,
    Noon,
}

#[derive(Parameters, Debug, Copy, Clone)]
pub struct Look {
    /// How many boats there are.
    #[parameter(default = 7, min = 1, max = 40)]
    pub boats: u32,
    #[parameter(default = Light::Dusk)]
    pub light: Light,
}

pub const LOOK: Look = Look {
    boats: 7,
    light: Light::Dusk,
};

pub fn harbor(
    world: World,
    look: Look,
    rng: &mut ChaCha20Rng,
) -> Result<impl FnMut(Context, &mut Canvas) + use<>> {
    let font = include_bytes!("../../../examples/docs_text/InstrumentSans.ttf");
    let title = Font::from_bytes(&font[..])?.text("Harbor", world.width / 6.)?;
    let photo = include_bytes!("../../../docs/content/posts/images/image.png");
    let photo = Image::from_bytes(&photo[..])?.with_link("/photo.png?w=9&h=9");
    let waves = Fbm::<Perlin>::new(rng.random());
    // Threads are missing in WebAssembly, but paintings can still use this.
    let heights: Vec<f32> = (0..60)
        .into_par_iter()
        .map(|i| waves.noise(P2::new(i as f32 / 9., 0.3)) * world.height / 12.)
        .collect();

    Ok(move |ctx: Context, canvas: &mut Canvas| {
        let sky = match look.light {
            Light::Dusk => LinSrgb::new(0.35, 0.08, 0.1),
            Light::Noon => LinSrgb::new(0.2, 0.5, 0.8),
        };
        let top = P2::new(0., world.height);
        canvas.set_gradient(
            &Gradient::linear(P2::origin(), top)
                .color(0.3, LinSrgb::new(0.9, 0.5, 0.2))
                .color(1., sky),
        );
        canvas.paint(Filled(world));

        let sun = Ellipse::circle(world.center(), world.height / 5.);
        canvas.clip(sun, |canvas| {
            canvas.set_image(&photo.covering(world.rect()));
            canvas.paint(Filled(world));
        });
        // Lines need a mask instead of a clip path.
        let ring = Stroked {
            element: sun,
            width: world.height / 50.,
        };
        canvas.clip(ring, |canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(world));
        });

        canvas.set_color(LinSrgb::new(0.02, 0.05, 0.12));
        canvas.move_to(P2::origin());
        for (i, height) in heights.iter().enumerate() {
            let x = world.width * i as f32 / (heights.len() - 1) as f32;
            canvas.line_to(P2::new(x, world.height / 3. + height));
        }
        canvas.line_to(P2::new(world.width, 0.));
        canvas.fill();

        for mode in [BlendMode::Multiply, BlendMode::Screen, BlendMode::Add] {
            canvas.set_blend_mode(mode);
            canvas.set_color_alpha(Hsv::new(ctx.rng.random_range(0.0..360.), 0.6, 0.6), 0.5);
            let x = ctx.rng.random_range(0.0..world.width);
            canvas.paint(Filled(Ellipse::circle(
                P2::new(x, world.height * 0.7),
                world.height / 9.,
            )));
        }
        canvas.set_blend_mode(BlendMode::Normal);

        canvas.set_color(LinSrgb::new(1., 0.9, 0.8));
        canvas.set_line_ends(LineEnds::Round);
        for _ in 0..look.boats {
            let place = P2::new(
                ctx.rng.random_range(0.0..world.width),
                ctx.rng.random_range(0.0..world.height / 4.),
            );
            let boat = Ngon::triangle(place, world.height / 25.);
            canvas.paint(Stroked {
                element: boat,
                width: world.height / 200.,
            });
        }
        let place = P2::new(world.width / 2., world.height * 0.8);
        canvas.paint(Filled(title.clone().at(place, Align::Center)));
    })
}
