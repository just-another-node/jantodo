use crate::components::core::CssLinker;
use crate::components::feedback::toast::ToastType;
use crate::components::feedback::toast_stack::{ToastDispatch, ToastItem};
use crate::core::settings::colours;
use crate::core::utils::log::{self, LogType};
use dioxus::html::geometry::ClientPoint;
use dioxus::prelude::*;

#[derive(Clone, Copy, Debug, Default)]
struct Bounds {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}
impl Bounds {
    fn point(&self, client_x: f64, client_y: f64) -> Option<(f64, f64)> {
        if self.width <= 0.0 || self.height <= 0.0 {
            return None;
        }
        Some((
            ((client_x - self.left) / self.width).clamp(0.0, 1.0),
            ((client_y - self.top) / self.height).clamp(0.0, 1.0),
        ))
    }

    fn horizontal_point(&self, client_x: f64) -> Option<f64> {
        if self.width <= 0.0 {
            return None;
        }
        Some(((client_x - self.left) / self.width).clamp(0.0, 1.0))
    }

    async fn get(
        element: Signal<Option<std::rc::Rc<MountedData>>>,
        toast_dispatch: &mut ToastDispatch,
        measuring: &'static str,
    ) -> Option<Self> {
        let Some(element) = element() else {
            return None;
        };
        match element.get_client_rect().await {
            Ok(rect) => {
                return Some(Self {
                    left: rect.origin.x,
                    top: rect.origin.y,
                    width: rect.size.width,
                    height: rect.size.height,
                });
            }
            Err(error) => {
                let _ = log::new(
                    "colour_picker.rs",
                    format!("Failed to measure {measuring}: {error:?}"),
                    LogType::Error,
                );
                toast_dispatch.add(ToastItem::init(
                    "Error".into(),
                    "Something went wrong while selecting a colour.".into(),
                    ToastType::Danger,
                ));
                return None;
            }
        }
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct ColourPickerProps {
    colour: Signal<colours::RGB>,
    on_change: EventHandler<colours::RGB>,
}

#[component]
pub fn ColourPicker(props: ColourPickerProps) -> Element {
    let mut hsv = use_signal(|| colours::HSV::from_rgb(&props.colour.read()));
    use_effect(move || {
        hsv.set(colours::HSV::from_rgb(&props.colour.read()));
    });

    let mut saturation_element = use_signal(|| None::<std::rc::Rc<MountedData>>);
    let mut sat_bounds = use_signal(Bounds::default);
    let mut sat_dragging = use_signal(|| false);

    let mut hue_element = use_signal(|| None::<std::rc::Rc<MountedData>>);
    let mut hue_bounds = use_signal(Bounds::default);
    let mut hue_dragging = use_signal(|| false);

    let current = hsv();
    let hex = colours::HEX::from_hsv(&current);

    let sat_left = current.1;
    let sat_top = 100 - current.2.min(100);
    let hue_left = current.0 as f32 / 360.0 * 100.0;

    let mut toast_dispatch = use_context::<ToastDispatch>();

    rsx! {
        CssLinker { asset: asset!("./colour_picker.css") }

        div { class: "colour-picker__root",
            div {
                class: "colour-picker__saturation",
                style: "background: linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, transparent), hsl({current.0}, 100%, 50%);",
                onmounted: move |event| {
                    saturation_element.set(Some(event.data()));
                },
                onpointerdown: {
                    move |event| async move {
                        if let Some(bounds) = Bounds::get(
                                saturation_element,
                                &mut toast_dispatch,
                                "saturation",
                            )
                            .await
                        {
                            sat_bounds.set(bounds);
                            sat_dragging.set(true);
                            if let Some(next) = calculate_saturation(
                                sat_bounds(),
                                event.client_coordinates(),
                                &mut hsv,
                                &mut toast_dispatch,
                            ) {
                                props.on_change.call(colours::RGB::from_hsv(&next));
                            }
                        }
                    }
                },
                onpointermove: {
                    move |event| {
                        if !sat_dragging() {
                            return;
                        }
                        if let Some(next) = calculate_saturation(
                            sat_bounds(),
                            event.client_coordinates(),
                            &mut hsv,
                            &mut toast_dispatch,
                        ) {
                            props.on_change.call(colours::RGB::from_hsv(&next));
                        }
                    }
                },
                onpointerup: move |_| sat_dragging.set(false),
                onpointercancel: move |_| sat_dragging.set(false),
                onpointerleave: move |_| sat_dragging.set(false),
                div {
                    class: "colour-picker__saturation__indicator",
                    style: "left: {sat_left}%; top: {sat_top}%; background: {hex};",
                }
            }
            div {
                class: "colour-picker__hue",
                onmounted: move |event| {
                    hue_element.set(Some(event.data()));

                },
                onpointerdown: {
                    move |event| async move {
                        if let Some(bounds) = Bounds::get(hue_element, &mut toast_dispatch, "hue")
                            .await
                        {
                            hue_bounds.set(bounds);
                            hue_dragging.set(true);
                            if let Some(next) = calculate_hue(
                                hue_bounds(),
                                event.client_coordinates(),
                                &mut hsv,
                                &mut toast_dispatch,
                            ) {
                                props.on_change.call(colours::RGB::from_hsv(&next));
                            }
                        }
                    }
                },
                onpointermove: {
                    move |event| {
                        if !hue_dragging() {
                            return;
                        }
                        if let Some(next) = calculate_hue(
                            hue_bounds(),
                            event.client_coordinates(),
                            &mut hsv,
                            &mut toast_dispatch,
                        ) {
                            props.on_change.call(colours::RGB::from_hsv(&next));
                        }
                    }
                },
                onpointerup: move |_| hue_dragging.set(false),
                onpointercancel: move |_| hue_dragging.set(false),
                onpointerleave: move |_| hue_dragging.set(false),
                div {
                    class: "colour-picker__hue__indicator",
                    style: "left: {hue_left}%; background: {hex};",
                }
            }
        }
    }
}

fn calculate_saturation(
    bounds: Bounds,
    point: ClientPoint,
    hsv: &mut Signal<colours::HSV>,
    toast_dispatch: &mut ToastDispatch,
) -> Option<colours::HSV> {
    if let Some((x, y)) = bounds.point(point.x, point.y) {
        let next = colours::HSV(
            hsv().0,
            (x * 100.0).round() as u16,
            ((1.0 - y) * 100.0).round() as u16,
        );
        hsv.set(next);
        return Some(next);
    } else {
        let _ = log::new(
            "colour_picker.rs",
            format!("Saturation bounds are invalid."),
            LogType::Error,
        );
        toast_dispatch.add(ToastItem::init(
            "Error".into(),
            "Something went wrong while selecting a colour.".into(),
            ToastType::Danger,
        ));
        return None;
    }
}

fn calculate_hue(
    bounds: Bounds,
    point: ClientPoint,
    hsv: &mut Signal<colours::HSV>,
    toast_dispatch: &mut ToastDispatch,
) -> Option<colours::HSV> {
    if let Some(x) = bounds.horizontal_point(point.x) {
        let old = hsv();
        let next = colours::HSV(
            ((x * 360.0).round() as u16).min(359),
            if old.1 == 0 { 100 } else { old.1 },
            if old.2 == 0 { 100 } else { old.2 },
        );
        hsv.set(next);
        return Some(next);
    } else {
        let _ = log::new(
            "colour_picker.rs",
            format!("Hue bounds have invalid width."),
            LogType::Error,
        );
        toast_dispatch.add(ToastItem::init(
            "Error".into(),
            "Something went wrong while selecting a colour.".into(),
            ToastType::Danger,
        ));
        return None;
    }
}
