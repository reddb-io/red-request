use super::{FieldSize, navigation::nav_control_weighted, parts::{Chevron, Turn}, spec_sizes::field_step};
use crate::{Appearance, TextRole, TypeRole as _, specs::disclosure as disclosure_spec};
use gpui_kit::{
    AnyElement, App, ElementId, Entity, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    base::{Button, Collapsible},
    div, prelude::FluentBuilder as _, px,
};
use std::rc::Rc;

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// How a Disclosure is drawn: `Framed` (default), a bordered panel under a
/// control-height header, or the quiet `Flush`, with no frame and no inset and a
/// row-height header whose title is an eyebrow.
pub type DisclosureVariant = disclosure_spec::Variant;

/// A single expandable region with a named, keyboard-operable button.
#[derive(IntoElement)]
pub struct Disclosure {
    appearance: Appearance,
    id: ElementId,
    label: SharedString,
    open: Option<bool>,
    disabled: bool,
    variant: Option<DisclosureVariant>,
    size: FieldSize,
    content: Option<AnyElement>,
    on_open_change: Option<OpenChange>,
    /// Drawn inside another frame, such as a Callout's: see [`Disclosure::plain`].
    plain: Option<(Hsla, TextRole)>,
}

impl Disclosure {
    /// Creates a closed disclosure. The button and region use `(id, "trigger")`
    /// and `(id, "panel")` as their identities.
    pub fn new(
        appearance: &Appearance,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            appearance: appearance.clone(),
            id: id.into(),
            label: label.into(),
            open: None,
            disabled: false,
            variant: None,
            size: FieldSize::default(),
            content: None,
            on_open_change: None,
            plain: None,
        }
    }

    /// Drawn inside a frame that already has one, as the web Callout draws its
    /// Disclosure: no border and no panel inset, the trigger flush with the text
    /// beside it and set in `role`, bold, in `ink`.
    pub(crate) fn plain(mut self, ink: Hsla, role: TextRole) -> Self {
        self.plain = Some((ink, role));
        self
    }

    /// Supplies a controlled open value. Without it the button owns the open state.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Disables activation while preserving the current open value.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets how the region is drawn: `Framed` (default) or the quiet `Flush`.
    pub fn variant(mut self, variant: DisclosureVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Sizes the header and the panel together, relative to Density. `Md` by default, under a
    /// header as tall as an `Sm` control; a `Flush` header steps on the rows.
    pub fn size(mut self, size: FieldSize) -> Self {
        self.size = size;
        self
    }

    /// Supplies the panel, which is only mounted while expanded.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Reports the next open value when the user activates the button.
    pub fn on_open_change(
        mut self,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(change));
        self
    }
}

/// The open state a [`Disclosure`] without an `open` of its own keeps, for a component that
/// answers to it. Read it where the disclosure is drawn: it belongs to that place.
pub(crate) fn kept_open(id: &ElementId, window: &mut Window, cx: &mut App) -> Entity<bool> {
    window.use_keyed_state((id.clone(), "open"), cx, |_, _| false)
}

impl RenderOnce for Disclosure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let appearance = &self.appearance.for_app(cx);
        let local = self
            .open
            .is_none()
            .then(|| kept_open(&self.id, window, cx));
        let open = self
            .open
            .unwrap_or_else(|| local.as_ref().is_some_and(|state| *state.read(cx)));
        // The web's `border-muted`, as a Card's edge.
        let rule = appearance.palette().border_muted().gpui();
        // The Spec owns the flush header's row height, eyebrow role, muted ink
        // and missing inset, and the panel's inset, the same as the web recipe.
        let variant = self.variant.unwrap_or(if appearance.quiet_defaults() { DisclosureVariant::Flush } else { DisclosureVariant::Framed });
        let slots = disclosure_spec::resolve(disclosure_spec::Props { size: field_step!(disclosure_spec, self.size), variant });
        let flush = variant == DisclosureVariant::Flush;
        let plain = self.plain;
        let framed = !flush && plain.is_none();
        let ink = appearance.palette().ink.gpui();
        // A panel opened after it was seen closed unfolds, as the web `data-unfold`.
        let unfolded = super::motion::unfold_progress((self.id.clone(), "panel"), open, appearance, window, cx);
        let glyph = header_glyph(appearance, self.size, flush);
        let chevron = Chevron::new(appearance, (self.id.clone(), "chevron"), open, Turn::Half, glyph);
        // The web's trigger is a Button one step quieter than the size: its text role at medium
        // weight, that text's glyph, and a flush header that keeps its row.
        let trigger = nav_control_weighted(
            Button::new((self.id.clone(), "trigger"))
                .accessibility_label(self.label.clone())
                .aria_expanded(open)
                .disabled(self.disabled),
            appearance,
            if flush { self.label.to_uppercase().into() } else { self.label.clone() },
            self.disabled,
            if plain.is_some() { FontWeight::BOLD } else { FontWeight::MEDIUM },
        )
        .when(framed, |trigger| {
            trigger
                .px(slots.trigger.resolve_padding_x(appearance))
                .type_role(appearance, slots.trigger.resolve_role(appearance).unwrap_or(TextRole::Caption))
                .font_weight(FontWeight::MEDIUM)
        })
        .when(flush, |trigger| {
            // A flush header changes only its ink, open or under a pointer.
            slots
                .trigger
                .apply_styled(trigger, appearance)
                .rounded(px(0.))
                .when(open, |trigger| trigger.text_color(ink))
                .hover(move |style| style.text_color(ink))
        })
        .h(slots.trigger.resolve_min_height(appearance).unwrap_or(appearance.spatial().control_height_sm()))
        .when_some(plain, |trigger, (ink, role)| {
            trigger
                .px(px(0.))
                .type_role(appearance, role)
                .font_weight(FontWeight::BOLD)
                .text_color(ink)
        })
        .w_full()
        .justify_between()
        .gap(appearance.spatial().gap_md())
        .child(
            div()
                .flex_shrink_0()
                .text_color(appearance.palette().muted.gpui())
                .child(chevron),
        )
        .on_click(move |_, window, cx| {
            let next = local.as_ref().map_or(!open, |state| {
                state.update(cx, |current, cx| {
                    *current = !*current;
                    cx.notify();
                    *current
                })
            });
            if let Some(change) = &self.on_open_change {
                change(&next, window, cx);
            }
        });
        Collapsible::new()
            .open(open)
            .flex()
            .flex_col()
            .min_w_0()
            .when(framed, |root| {
                root.border_1().border_color(rule).rounded(appearance.radius())
            })
            .child(trigger)
            .content(super::motion::unfold(
                slots
                    .content
                    .apply(appearance.text(TextRole::Body), appearance)
                    .id((self.id.clone(), "panel"))
                    .test_support()
                    .role(Role::Region)
                    .aria_label(self.label)
                    .min_w_0()
                    .flex_col()
                    .when(framed, |panel| panel.border_t_1().border_color(rule))
                    // Inside a frame the body follows its title as a Callout's does.
                    .when(plain.is_some(), |panel| {
                        panel.p(px(0.)).pt(appearance.spatial().gap_sm())
                    })
                    .children(self.content),
                unfolded,
            ))
    }
}

/// The chevron of a section's header at each size, as the web's Button pairs it with the words;
/// the largest header reads in the heading role unless it is a `quiet` eyebrow.
pub(super) fn header_glyph(a: &Appearance, size: FieldSize, quiet: bool) -> Pixels {
    match size {
        FieldSize::Xs | FieldSize::Sm | FieldSize::Md => px(a.caption_glyph().size),
        FieldSize::Xl if !quiet => a.heading_glyph(),
        FieldSize::Lg | FieldSize::Xl => px(a.label_glyph().size),
    }
}

#[cfg(test)]
mod tests {
    use crate::specs::{SpecBorder, SpecPadding, disclosure as disclosure_spec};

    /// The `flush` header has no frame, no edge and no inline inset, so its
    /// title starts on the content line, as the web's.
    #[test]
    fn a_flush_header_has_no_edge_and_no_inset() {
        let slots = disclosure_spec::resolve(disclosure_spec::Props {
            size: disclosure_spec::Size::Md,
            variant: disclosure_spec::Variant::Flush,
        });
        assert_eq!(slots.root.border, Some(SpecBorder::None));
        assert_eq!(slots.trigger.border, Some(SpecBorder::None));
        assert_eq!(slots.trigger.padding_x, Some(SpecPadding::None));
    }
}
