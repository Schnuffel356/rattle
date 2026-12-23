//! An app that is laid out by its window's size and the user's preferences.
//!
//! The first state reports what the browser knows, so the first frame is
//! already right. Each `window-change` reports again, and only the signals
//! whose value changed are woken. The browser test (stack/ui-web/tests.js)
//! runs it with sizes and preferences of its own.

use ui::element::{Element, Node};
use ui_state::events::{Control, Event};
use ui_state::observe::Size;
use ui_state::runtime::{App, Outbox};
use ui_state::signals::{Reader, Signal};
use ui_state::window::{ColorScheme, Condition, Query, Window};
use ui_web::{environment, report};

/// Whoever reads the query below.
const LAYOUT: Reader = 1;

struct Panes;

struct State {
    window: Window,
    narrow: Signal,
    /// How often the layout changed.
    turns: u32,
}

fn first() -> State {
    let mut window = Window::new(Size { width: 0.0, height: 0.0 });
    report(&mut window);
    let narrow = window.watch(Query::all([Condition::MaxWidth(500.0)]));
    window.read_query(narrow, LAYOUT);
    State { window, narrow, turns: 0 }
}

fn shown(state: &State) -> String {
    let now = state.window.environment();
    let layout = if state.window.peek_query(state.narrow) == Some(true) { "narrow" } else { "wide" };
    let scheme = if now.color_scheme == ColorScheme::Dark { "dark" } else { "light" };
    let motion = if now.reduced_motion { "still" } else { "moving" };
    format!("{} by {}, {layout}, turned {}, {scheme}, {motion}", now.size.width, now.size.height, state.turns)
}

impl App for Panes {
    type State = State;
    type Msg = ();

    fn update(_: &mut State, _: (), _: &mut Outbox<()>) {}

    fn on_event(state: &mut State, name: &str, _: Event<'_>, _: &mut Control, _: &mut Outbox<()>) {
        if name == "changed" {
            report(&mut state.window);
            if state.window.take_woken().contains(&LAYOUT) {
                state.turns += 1;
                state.window.read_query(state.narrow, LAYOUT);
            }
        }
    }

    fn view(state: &State) -> Element {
        let text = Node::new("output").unwrap().child(Element::text(&shown(state))).unwrap();
        let root = Node::new("main").unwrap().attr("data-on-window-change", "changed").unwrap();
        Element::node(root.child(Element::node(text)).unwrap())
    }

    fn message(_: &str) -> Option<()> {
        None
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ui_start() -> usize {
    ui_web::start::<Panes>(first())
}

/// Whether the host has told the app anything yet, for a page that starts
/// the app without a browser's values.
#[unsafe(no_mangle)]
pub extern "C" fn ui_has_environment() -> u32 {
    environment().is_some() as u32
}
