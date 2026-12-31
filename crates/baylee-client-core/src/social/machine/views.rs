//! The tabs that stand: the fixed ones, one for each group and one for each
//! person written with, and what each shows and writes to.
use super::super::tabs::{ChatTab, ChatView, TabFilter};
use super::{Conv, ConvId, LineKind, Social, TableContext};

impl Social {
    /// Correction from the device clock to the clock that dates incoming chat.
    #[must_use]
    pub const fn message_clock_offset_ms(&self) -> i64 {
        self.clock_offset
    }

    /// The tabs, in drawn order: All, the lobby, the game's log while a game
    /// is open, the table and the team while there is one, the groups by the
    /// drawer's order, and the people written with, the newest first.
    ///
    /// A person's tab goes when it is closed and comes back with the next
    /// message. One without a line stands while it is the one `shown` or
    /// something begun waits in it.
    #[must_use]
    pub fn views(&self, shown: &ChatView, in_game: bool) -> Vec<ChatView> {
        let table = self.table.as_ref();
        let mut out: Vec<ChatView> = ChatTab::ALL
            .into_iter()
            .filter(|tab| match tab {
                ChatTab::All | ChatTab::Global => true,
                ChatTab::Log => in_game,
                ChatTab::Table => table.is_some_and(|t| t.table_conv().is_some()),
                ChatTab::Team => table.is_some_and(|t| t.team_conv().is_some()),
                ChatTab::Private | ChatTab::Group => false,
            })
            .map(ChatView::Fixed)
            .collect();
        out.extend(self.contacts.groups.iter().map(|group| {
            ChatView::With(Conv::Group {
                id: group.id.clone(),
            })
        }));
        let mut people: Vec<(u64, &ConvId)> = self
            .convs
            .iter()
            .filter(|conv| conv.open && matches!(conv.id, Conv::Dm { .. }))
            .filter_map(|conv| {
                // The last thing said, not the last notice: a friend's new
                // key is no reason to come to the front.
                let said = conv.lines.iter().rev().find(|line| {
                    matches!(
                        line.kind,
                        LineKind::Message { .. } | LineKind::Unopened { .. }
                    )
                });
                let at = said.or(conv.lines.last()).map(|line| line.at);
                let begun = shown.own() == Some(&conv.id) || self.composer.has_draft(&conv.id);
                at.or(begun.then_some(u64::MAX)).map(|at| (at, &conv.id))
            })
            .collect();
        people.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
        out.extend(people.into_iter().map(|(_, id)| ChatView::With(id.clone())));
        out
    }

    /// The conversation a tab writes to, if it writes to one.
    #[must_use]
    pub fn view_conv(&self, view: &ChatView) -> Option<ConvId> {
        match view {
            ChatView::With(conv) => Some(conv.clone()),
            ChatView::Fixed(ChatTab::Global) => Some(Conv::Global),
            ChatView::Fixed(ChatTab::Table) => {
                self.table.as_ref().and_then(TableContext::table_conv)
            }
            ChatView::Fixed(ChatTab::Team) => self.table.as_ref().and_then(TableContext::team_conv),
            ChatView::Fixed(_) => None,
        }
    }

    /// What a tab shows.
    #[must_use]
    pub fn view_filter(&self, view: &ChatView) -> TabFilter {
        let stored = self.prefs.filter(view.tab());
        match view {
            ChatView::Fixed(_) => stored,
            ChatView::With(conv) => TabFilter::of_one(conv, &stored),
        }
    }

    /// The unread count a tab carries, and whether it is urgent. All and the
    /// log carry none: what is unread stands on its own tab.
    #[must_use]
    pub fn view_unread(&self, view: &ChatView) -> (u32, bool) {
        if view.tab().is_chat() {
            self.unread_where(&self.view_filter(view))
        } else {
            (0, false)
        }
    }

    /// The name of a person's or a group's tab.
    #[must_use]
    pub fn view_title(&self, view: &ChatView) -> Option<String> {
        view.own().map(|conv| self.title_of(conv))
    }

    /// The tab after `shown` one can write in, or the one before it.
    #[must_use]
    pub fn next_view(&self, shown: &ChatView, in_game: bool, forward: bool) -> Option<ChatView> {
        let views = self.views(shown, in_game);
        let at = views.iter().position(|view| view == shown);
        let n = views.len();
        (1..=n)
            .map(|step| match (at, forward) {
                (Some(at), true) => (at + step) % n,
                (Some(at), false) => (at + n - step) % n,
                (None, true) => step - 1,
                (None, false) => n - step,
            })
            .filter_map(|i| views.get(i))
            .find(|view| self.view_conv(view).is_some())
            .filter(|view| *view != shown)
            .cloned()
    }

    /// Where something unread waits: the table's own first, then the team's,
    /// then a person's, then a group's, then the lobby's.
    #[must_use]
    pub fn waiting_view(&self, shown: &ChatView, in_game: bool) -> Option<ChatView> {
        let rank = |view: &ChatView| match view.tab() {
            ChatTab::Table => 0,
            ChatTab::Team => 1,
            ChatTab::Private => 2,
            ChatTab::Group => 3,
            _ => 4,
        };
        self.views(shown, in_game)
            .into_iter()
            .filter(|view| self.view_unread(view).0 > 0)
            .min_by_key(rank)
    }
}
