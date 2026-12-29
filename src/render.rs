use nimuo::{
    AlignItems, AnyElement, Color, FlexDirection, FlexWrap, FontWeight, IntoElement, ObjectFit,
    Position, Shadow, SvgSource, Text, TextAlign, View, image, percent, rgba, skia, svg, text,
    view,
};

use crate::{Background, Command, Group, Icon, Menu, theme::Palette};

impl IntoElement for Menu {
    fn into_element(self) -> AnyElement {
        let Menu {
            background,
            icon,
            title,
            subtitle,
            commands,
            groups,
            columns,
            theme,
            footer,
        } = self;
        let palette = Palette::from(theme);
        let background = background
            .filter(|b| !matches!(b, Background::Linear { colors, .. } if colors.is_empty()));
        let tint = match &background {
            None => false,
            Some(Background::Solid(color)) => color.a() == 255,
            Some(Background::Linear { colors, .. }) => colors.iter().all(|color| color.a() == 255),
            Some(Background::Image(_) | Background::Svg(_)) => true,
        };
        let mut menu = view().px(24).py(16).gap(16).when(tint, |menu| {
            let edge = palette.overlay;
            let middle = edge.with_a(0x3c);
            menu.bg_linear(180, [edge, edge, middle, middle, middle, edge, edge])
        });

        let header_icon = icon_row(icon, 48, 12, palette.primary);
        let has_text = !title.is_empty() || !subtitle.is_empty();
        let has_header = has_text || header_icon.is_some();
        if has_header {
            let header = view()
                .gap(4)
                .when(!title.is_empty(), |header| {
                    header.child(shadowed_text(
                        || {
                            text(&title)
                                .font_size(36)
                                .line_height(48)
                                .font_weight(FontWeight::SemiBold)
                                .text_color(palette.primary)
                        },
                        2,
                        4.,
                        rgba(0x00000026),
                    ))
                })
                .when(!subtitle.is_empty(), |header| {
                    header.child(shadowed_text(
                        || {
                            text(&subtitle)
                                .font_size(16)
                                .line_height(24)
                                .text_color(palette.secondary)
                        },
                        1,
                        3.,
                        rgba(0x0000001f),
                    ))
                });
            let header = match header_icon {
                Some(row) => row.when(has_text, |row| row.child(header.min_w(0).flex_grow(1))),
                None => header,
            };
            menu = menu.child(header.px(16).py(12));
        }

        if !commands.is_empty() {
            menu = menu.child(panel(&palette).child(command_grid(commands, columns, &palette)));
        }
        for Group {
            icon,
            name,
            commands,
        } in groups
        {
            if commands.is_empty() {
                continue;
            }
            let heading = (!name.is_empty()).then(|| {
                text(name)
                    .font_size(20)
                    .line_height(28)
                    .font_weight(FontWeight::SemiBold)
                    .text_color(palette.accent)
            });
            let section = panel(&palette);
            let section = match icon_row(icon, 28, 8, palette.accent) {
                Some(row) => section.child(row.when_some(heading, |row, heading| {
                    row.child(heading.min_w(0).flex_grow(1))
                })),
                None => section.when_some(heading, View::child),
            };
            menu = menu.child(section.child(command_grid(commands, columns, &palette)));
        }

        let menu = menu.when(!footer.trim().is_empty(), |menu| {
            let footer = view().child(shadowed_text(
                || {
                    text(&footer)
                        .w(percent(100))
                        .text_align(TextAlign::Center)
                        .font_size(14)
                        .line_height(21)
                        .text_color(palette.secondary)
                },
                1,
                3.,
                rgba(0x0000001f),
            ));
            menu.child(footer.px(16).py(12))
        });
        backdrop(background, &palette).child(menu).into_element()
    }
}

fn shadowed_text<F: Fn() -> Text>(build: F, y: i32, radius: f64, color: Color) -> View {
    view()
        .position(Position::Relative)
        .child(
            build()
                .position(Position::Absolute)
                .top(y)
                .left(0)
                .w(percent(100))
                .text_color(color)
                .blur(radius * 0.5),
        )
        .child(build())
}

fn backdrop(background: Option<Background>, palette: &Palette) -> View {
    let root = view().w(percent(100)).min_w(0).clip(true);
    match background {
        None => {
            use skia::gradient::{Colors, Gradient, Interpolation, shaders};

            let glow = palette.glow;
            let light = palette.highlight;
            let clear = light.with_a(0);
            root.bg_linear(120, palette.aurora).child(
                nimuo::canvas(move |canvas, rect| {
                    canvas.save();
                    canvas.translate((rect.left, rect.top));
                    canvas.scale((rect.width(), rect.height()));
                    let radial = |center: (f32, f32), radius, stops: &[(f32, Color)]| {
                        let (positions, colors) = stops
                            .iter()
                            .map(|&(position, c)| {
                                let color = skia::Color::from_argb(c.a(), c.r(), c.g(), c.b());
                                (position, skia::Color4f::from(color))
                            })
                            .unzip::<_, _, Vec<_>, Vec<_>>();
                        let gradient = Gradient::new(
                            Colors::new(&colors, Some(&positions), skia::TileMode::Clamp, None),
                            Interpolation::default(),
                        );
                        if let Some(shader) =
                            shaders::radial_gradient((center, radius), &gradient, None)
                        {
                            canvas.draw_rect(
                                skia::Rect::from_wh(1., 1.),
                                skia::Paint::default().set_shader(shader),
                            );
                        }
                    };
                    radial(
                        (0.78, 0.05),
                        0.52,
                        &[
                            (0., glow),
                            (0.42, glow.with_a(glow.a() / 2)),
                            (1., glow.with_a(0)),
                        ],
                    );
                    radial(
                        (-0.55, -0.72),
                        1.7,
                        &[
                            (0., clear),
                            (0.68, clear),
                            (0.84, light.with_a(light.a() / 3)),
                            (0.9, light),
                            (0.91, clear),
                            (0.935, light.with_a(light.a() / 5)),
                            (0.943, clear),
                            (1., clear),
                        ],
                    );
                    canvas.restore();
                })
                .position(Position::Absolute)
                .top(0)
                .left(0)
                .size_full(),
            )
        }
        Some(Background::Solid(color)) => root.bg(color),
        Some(Background::Linear { angle, colors }) => root.bg_linear(angle, colors),
        Some(Background::Image(value)) => root.bg_linear(125, palette.background).child(
            image(value)
                .position(Position::Absolute)
                .top(0)
                .left(0)
                .size_full()
                .object_fit(ObjectFit::Cover),
        ),
        Some(Background::Svg(value)) => root.bg_linear(125, palette.background).child(
            svg(value)
                .position(Position::Absolute)
                .top(0)
                .left(0)
                .size_full()
                .object_fit(ObjectFit::Cover),
        ),
    }
}

fn grain() -> nimuo::Canvas {
    nimuo::canvas(|canvas, rect| {
        let inset = skia::Rect::new(
            rect.left + 1.,
            rect.top + 1.,
            rect.right - 1.,
            rect.bottom - 1.,
        );
        canvas.clip_rrect(skia::RRect::new_rect_xy(inset, 20., 20.), None, true);
        let mut seed = 0xa812f3c5u32;
        let width = rect.width() as i32;
        let height = rect.height() as i32;
        if width <= 0 || height <= 0 {
            return;
        }
        let stride = width as usize * 4;
        for y in (0..height).step_by(64) {
            let rows = (height - y).min(64);
            let mut pixels = Vec::with_capacity(stride * rows as usize);
            for _ in 0..rows as usize * width as usize {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let value = if seed & 1 == 0 { 255 } else { 0 };
                pixels.extend_from_slice(&[value, value, value, (seed >> 27) as u8 / 3]);
            }
            let info = skia::ImageInfo::new(
                (width, rows),
                skia::ColorType::RGBA8888,
                skia::AlphaType::Unpremul,
                None,
            );
            let data = skia::Data::new_with_owner(pixels);
            if let Some(image) = skia::images::raster_from_data(&info, data, stride) {
                canvas.draw_image(image, (rect.left, rect.top + y as f32), None);
            }
        }
    })
    .position(Position::Absolute)
    .top(0)
    .left(0)
    .size_full()
    .rounded(21)
    .clip(true)
}

fn panel(palette: &Palette) -> View {
    view()
        .position(Position::Relative)
        .p(20)
        .gap(16)
        .rounded(22)
        .border(1)
        .clip(true)
        .border_color(palette.panel_border)
        .backdrop_blur(21)
        .bg_linear(145, palette.acrylic)
        .child(grain())
        .shadow(Shadow {
            y: 6.,
            ..Shadow::glow(palette.shadow, 16)
        })
}

fn command_grid(commands: Vec<Command>, columns: u16, palette: &Palette) -> View {
    view()
        .grid_cols(columns.max(1))
        .gap_x(24)
        .gap_y(20)
        .children(
            commands
                .into_iter()
                .map(|command| command_item(command, palette)),
        )
}

fn command_item(
    Command {
        name,
        description,
        aliases,
        icon,
    }: Command,
    palette: &Palette,
) -> View {
    let mut heading = view()
        .flex_direction(FlexDirection::Row)
        .flex_wrap(FlexWrap::Wrap)
        .align_items(AlignItems::Center)
        .gap(8);
    let mut has_heading = !name.is_empty();
    if has_heading {
        heading = heading.child(
            text(name)
                .min_w(0)
                .font_size(18)
                .line_height(26)
                .font_weight(FontWeight::SemiBold)
                .text_color(palette.primary),
        );
    }
    for alias in aliases.into_iter().filter(|alias| !alias.is_empty()) {
        heading = heading.child(
            view()
                .min_w(0)
                .max_w(percent(100))
                .px(8)
                .py(2)
                .rounded(6)
                .bg(palette.accent_background)
                .child(
                    text(alias)
                        .font_size(13)
                        .line_height(20)
                        .font_weight(FontWeight::Medium)
                        .text_color(palette.accent),
                ),
        );
        has_heading = true;
    }
    let has_content = has_heading || !description.is_empty();
    let content = |column: View| {
        column
            .gap(6)
            .when(has_heading, |column| column.child(heading))
            .when(!description.is_empty(), |column| {
                column.child(
                    text(description)
                        .font_size(15)
                        .line_height(23)
                        .text_color(palette.secondary),
                )
            })
    };
    let item = match icon_row(icon, 24, 12, palette.primary) {
        Some(row) => row.when(has_content, |row| {
            row.child(content(view().min_w(0).flex_grow(1)))
        }),
        None => content(view()),
    };
    item.min_w(0)
}

fn icon_row(icon: Option<Icon>, size: i32, gap: i32, color: Color) -> Option<View> {
    let icon = match icon? {
        Icon::Text(value) | Icon::Svg(value) if value.trim().is_empty() => return None,
        Icon::Text(value) => text(value)
            .font_size(size * 3 / 4)
            .line_height(size)
            .text_align(TextAlign::Center)
            .text_color(color)
            .w(size)
            .flex_shrink(0)
            .into_element(),
        Icon::Image(value) => image(value).size(size, size).flex_shrink(0).into_element(),
        Icon::Svg(value) => svg(icon_svg(value, color))
            .size(size, size)
            .flex_shrink(0)
            .into_element(),
    };
    Some(
        view()
            .flex_direction(FlexDirection::Row)
            .align_items(AlignItems::Start)
            .gap(gap)
            .child(icon),
    )
}

fn icon_svg(value: String, color: Color) -> SvgSource {
    let bytes = match SvgSource::from(value) {
        SvgSource::Bytes(bytes) => bytes,
        SvgSource::Path(path) => match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(_) => return SvgSource::Path(path),
        },
    };
    let mut source = match String::from_utf8(bytes) {
        Ok(source) => source,
        Err(error) => return SvgSource::Bytes(error.into_bytes()),
    };
    if source.contains("currentColor")
        && let Some(start) = source.find("<svg")
        && let Some((attrs, _)) = source[start..].split_once('>')
        && !attrs
            .split_whitespace()
            .any(|attr| attr == "color" || attr.starts_with("color="))
    {
        source.insert_str(
            start + "<svg".len(),
            &format!(
                " color=\"#{:02x}{:02x}{:02x}\"",
                color.r(),
                color.g(),
                color.b()
            ),
        );
    }
    SvgSource::Bytes(source.into_bytes())
}
