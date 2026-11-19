use data::{Config, Preview, preview};
use iced::Length::Fit;
use iced::widget::{button, column, container, stack, text};
use iced::{ContentFit, Fill, Padding, Widget};

use super::Element;
use crate::widget::animated_image::request::{PlaybackTrigger, Request};
use crate::widget::{animated_image, image};
use crate::{Theme, font, theme};

fn preview_card_parts<'a, M: 'a>(
    preview: &'a preview::Card,
    config: &'a Config,
    theme: &'a Theme,
    on_request: Option<fn(Request) -> M>,
) -> (Element<'a, M>, Element<'a, M>, Option<Element<'a, M>>) {
    let preview::Card {
        image: card_image,
        title,
        description,
        ..
    } = preview;

    let title = text(title)
        .style(theme::text::primary)
        .font_maybe(theme::font_style::primary(theme).map(font::get))
        .boxed();

    let description = description
        .as_ref()
        .map(|description| {
            container(
                text(description)
                    .wrapping(text::Wrapping::WordOrGlyph)
                    .style(theme::text::secondary)
                    .font_maybe(
                        theme::font_style::secondary(theme).map(font::get),
                    ),
            )
            .clip(false)
            .height(Fit.max(config.preview.card.description_max_height))
        })
        .boxed();

    let image = config.preview.card.show_image.then(|| {
        container(preview_image(
            card_image,
            config.preview.card.round_image_corners,
            ContentFit::ScaleDown,
            on_request.zip(PlaybackTrigger::from_config(
                &config.preview.image.animation,
            )),
        ))
        .padding(Padding::default().top(8))
        .height(Fit.max(config.preview.card.image_max_height))
        .boxed()
    });

    (title, description, image)
}

pub fn preview_content<'a, M: 'a + Clone>(
    preview: &'a Preview,
    config: &'a Config,
    theme: &'a Theme,
    on_request: Option<fn(Request) -> M>,
    on_image_press: Option<M>,
) -> Element<'a, M> {
    match preview {
        Preview::Card(preview) => {
            let (title, description, image) =
                preview_card_parts(preview, config, theme, on_request);

            let image = image.map(|image| match on_image_press {
                Some(on_image_press) => button(image)
                    .on_press(on_image_press)
                    .padding(0)
                    .style(theme::button::bare)
                    .boxed(),
                None => image,
            });

            container(
                column![title, description, image]
                    .spacing(8)
                    .width(Fit.max(config.preview.card.max_width)),
            )
            .padding(8)
            .boxed()
        }

        Preview::Image(img) => container(preview_image(
            img,
            config.preview.image.round_corners,
            ContentFit::ScaleDown,
            on_request.zip(PlaybackTrigger::from_config(
                &config.preview.image.animation,
            )),
        ))
        .width(Fit.max(config.preview.image.max_width))
        .height(Fit.max(config.preview.image.max_height))
        .boxed(),
    }
}

type OnRequest<M> = (fn(Request) -> M, PlaybackTrigger);

fn preview_image<'a, M: 'a>(
    data: &'a data::Image,
    round_corners: bool,
    content_fit: ContentFit,
    request: Option<OnRequest<M>>,
) -> Element<'a, M> {
    let image = image::from_data(data, round_corners, content_fit);
    if matches!(
        data.format,
        data::image::Format::Raster(::image::ImageFormat::Gif)
    ) {
        let image = if let Some((on_request, trigger)) = request {
            animated_image::on_request(
                &data.path,
                image,
                on_request,
                round_corners,
                content_fit,
                trigger,
            )
        } else {
            image
        };
        stack![
            image,
            container(
                container(
                    text("GIF")
                        .size(10)
                        .line_height(1.0)
                        .style(theme::text::secondary)
                )
                .padding(2)
                .style(theme::container::transparent_overlay)
            )
            .padding(2)
            .width(Fill)
            .height(Fill)
            .align_x(iced::alignment::Horizontal::Right)
            .align_y(iced::alignment::Vertical::Bottom)
        ]
        .boxed()
    } else {
        image
    }
}
