//! Settings' local/offline player profiles. This portable build keeps account selection
//! local-first: Microsoft sign-in is not presented in the account settings UI.

use super::*;
use crate::glass_ui::{self as ui, white, Tone};
use horizon_theme::glass::{ink, radius};

impl Launcher {
    pub(super) fn glass_account(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let selected = account::offline::selected().ok().flatten();
        let profiles = account::offline::list();
        let (uuid, name, status) = if let Some(profile) = &selected {
            (
                Some(profile.uuid.clone()),
                profile.name.clone(),
                tr("Local profile · offline-mode servers only"),
            )
        } else {
            (
                None,
                tr("No local profile selected").to_string(),
                tr("Create or select a local profile to play offline."),
            )
        };

        let head = div()
            .flex_none()
            .size(px(56.))
            .rounded(px(14.))
            .overflow_hidden()
            .child(self.profile_heads.draw(uuid.as_deref(), 56., self.scale, &t));
        let header = div()
            .flex()
            .items_center()
            .gap(px(16.))
            .child(head)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .gap(px(8.))
                    .child(
                        div()
                            .font_family(horizon_theme::glass::DISPLAY_FONT)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(22.))
                            .line_height(px(28.))
                            .text_color(white(ink::FULL))
                            .truncate()
                            .child(name),
                    )
                    .child(
                        ui::text(14., FontWeight::NORMAL, 0.65)
                            .line_height(px(21.))
                            .child(status),
                    ),
            );

        let mut card = div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .rounded(px(16.))
            .bg(white(0.045))
            .border_1()
            .border_color(white(ui::edge::REST))
            .p(px(24.))
            .child(header)
            .child(
                div()
                    .font_family(horizon_theme::glass::DISPLAY_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(16.))
                    .text_color(white(ink::FULL))
                    .child(tr("Local player profiles")),
            );

        if profiles.is_empty() {
            card = card.child(
                ui::text(14., FontWeight::NORMAL, 0.65)
                    .line_height(px(22.))
                    .child(tr("No offline profiles yet. Create one from the portable command prompt:")),
            );
            card = card.child(
                div()
                    .rounded(px(radius::ROW))
                    .bg(white(0.06))
                    .p(px(12.))
                    .font_family(horizon_theme::glass::FONT)
                    .text_size(px(13.))
                    .text_color(white(ink::FULL))
                    .child("Horizon-Portable.cmd account offline add PlayerName"),
            );
            return card;
        }

        for profile in profiles {
            let who = profile.name.clone();
            let active = selected.as_ref().is_some_and(|p| p.uuid == profile.uuid);
            let mut row = div()
                .id(SharedString::from(format!("offline-profile-{}", profile.uuid)))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .h(px(48.))
                .px(px(12.))
                .rounded(px(radius::ROW))
                .border_1()
                .border_color(white(if active { 0.24 } else { ui::edge::REST }))
                .cursor_pointer()
                .hover(|s| s.bg(white(0.06)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(
                            div()
                                .size(px(8.))
                                .rounded_full()
                                .bg(white(if active { 0.9 } else { 0.25 })),
                        )
                        .child(
                            ui::text(14., FontWeight::MEDIUM, ink::FULL)
                                .child(profile.name),
                        ),
                );
            if active {
                row = row.child(
                    ui::text(12., FontWeight::MEDIUM, 0.65).child(tr("Selected")),
                );
            } else {
                row = row.child(
                    ui::text(12., FontWeight::MEDIUM, 0.65).child(tr("Select")),
                );
            }
            card = card.child(
                keyboard(row, &t).on_click(cx.listener(move |_, _: &ClickEvent, _, cx| {
                    let _ = account::offline::select(&who);
                    cx.notify();
                })),
            );
        }

        card.child(
            ui::text(12., FontWeight::NORMAL, 0.5)
                .line_height(px(19.))
                .child(tr("Local profiles work in single-player and on offline-mode servers only. Online-mode servers require an authenticated account.")),
        )
    }
}
