use nimuo::{
    AlignItems, AnyElement, Color, FlexDirection, FlexWrap, FontWeight, IntoElement, ObjectFit,
    Position, SvgSource, TextAlign, View, image, percent, svg, text, view,
};

use crate::{
    Background, Command, Group, Icon, Menu,
    font::{BODY_FONTS, HEADING_FONTS},
    theme::Palette,
};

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
        let secondary = if tint {
            palette.primary
        } else {
            palette.secondary
        };
        let mut menu = view()
            .px(24)
            .py(16)
            .gap(16)
            .when(tint, |menu| menu.bg(palette.background.with_a(0xad)));

        let header_icon = icon_row(icon, 48, 12, palette.primary);
        let has_text = !title.is_empty() || !subtitle.is_empty();
        let has_header = has_text || header_icon.is_some();
        let mut has_body = has_header || !commands.is_empty();
        if has_header {
            let header = view()
                .gap(4)
                .when(!title.is_empty(), |header| {
                    header.child(
                        text(title)
                            .font_families(HEADING_FONTS)
                            .font_size(32)
                            .line_height(40)
                            .font_weight(FontWeight::SemiBold)
                            .text_color(palette.primary),
                    )
                })
                .when(!subtitle.is_empty(), |header| {
                    header.child(
                        text(subtitle)
                            .font_families(BODY_FONTS)
                            .font_size(14)
                            .line_height(21)
                            .text_color(secondary),
                    )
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
            has_body = true;
            let heading = (!name.is_empty()).then(|| {
                text(name)
                    .font_families(HEADING_FONTS)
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
            let footer = view()
                .when(has_body, |footer| {
                    footer.border_top(1).border_color(palette.border)
                })
                .child(
                    text(footer)
                        .font_families(BODY_FONTS)
                        .w(percent(100))
                        .text_align(TextAlign::Center)
                        .font_size(14)
                        .line_height(21)
                        .text_color(secondary),
                );
            menu.child(footer.px(16).py(12))
        });
        backdrop(background, &palette).child(menu).into_element()
    }
}

fn backdrop(background: Option<Background>, palette: &Palette) -> View {
    let root = view().w(percent(100)).min_w(0).clip(true);
    match background {
        None => root.bg(palette.background),
        Some(Background::Solid(color)) => root.bg(color),
        Some(Background::Linear { angle, colors }) => root.bg_linear(angle, colors),
        Some(Background::Image(value)) => root.bg(palette.background).child(
            image(value)
                .position(Position::Absolute)
                .top(0)
                .left(0)
                .size_full()
                .object_fit(ObjectFit::Cover),
        ),
        Some(Background::Svg(value)) => root.bg(palette.background).child(
            svg(value)
                .position(Position::Absolute)
                .top(0)
                .left(0)
                .size_full()
                .object_fit(ObjectFit::Cover),
        ),
    }
}

fn panel(palette: &Palette) -> View {
    view()
        .p(16)
        .gap(12)
        .rounded(12)
        .border(1)
        .border_color(palette.border)
        .bg(palette.surface)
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
                .font_families(HEADING_FONTS)
                .min_w(0)
                .font_size(16)
                .line_height(24)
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
                        .font_families(BODY_FONTS)
                        .font_size(12)
                        .line_height(18)
                        .font_weight(FontWeight::Medium)
                        .text_color(palette.accent),
                ),
        );
        has_heading = true;
    }
    let has_content = has_heading || !description.is_empty();
    let content = |column: View| {
        column
            .gap(4)
            .when(has_heading, |column| column.child(heading))
            .when(!description.is_empty(), |column| {
                column.child(
                    text(description)
                        .font_families(BODY_FONTS)
                        .font_size(14)
                        .line_height(21)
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
