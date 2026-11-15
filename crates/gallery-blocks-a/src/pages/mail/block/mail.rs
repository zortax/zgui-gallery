use std::collections::{BTreeMap, BTreeSet};

use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui::{component, view};
use zgui_ui::prelude::*;

use super::data::{MESSAGES, Message, UNREAD};
use super::folders::FoldersProps;
use super::message_list::MessageListProps;
use super::reader::ReaderProps;

const CSS: &str = include_str!("block.css");

/// The mailbox every pane reads: which folder is open, which message is selected, what is
/// unread and where messages were moved.
#[derive(Copy, Clone)]
pub struct Mailbox {
    pub folder: RwSignal<String, LocalStorage>,
    pub selected: RwSignal<Option<u32>, LocalStorage>,
    pub unread: RwSignal<BTreeSet<u32>, LocalStorage>,
    /// Messages moved out of the folder they arrived in, by id.
    pub moved: RwSignal<BTreeMap<u32, &'static str>, LocalStorage>,
}

impl Mailbox {
    pub fn current() -> Self {
        use_local_context::<Self>().expect("the mail block provides a Mailbox")
    }

    /// The folder a message is in now.
    pub fn folder_of(self, message: &Message) -> &'static str {
        self.moved
            .with(|moved| moved.get(&message.id).copied())
            .unwrap_or(message.folder)
    }

    /// Every message in a folder or category, newest first.
    pub fn messages_in(self, folder: &str) -> Vec<&'static Message> {
        MESSAGES
            .iter()
            .filter(|message| {
                let here = self.folder_of(message);
                here == folder || (here == "inbox" && message.category == folder)
            })
            .collect()
    }

    pub fn unread_in(self, folder: &str) -> usize {
        let unread = self.unread.get();
        self.messages_in(folder)
            .iter()
            .filter(|message| unread.contains(&message.id))
            .count()
    }

    pub fn open(self, id: u32) {
        self.selected.set(Some(id));
        self.unread.update(|unread| {
            unread.remove(&id);
        });
    }

    /// Moves a message to another folder and selects the next one in the list.
    pub fn move_to(self, id: u32, folder: &'static str) {
        let current = self.folder.get_untracked();
        let list = self.messages_in(&current);
        let next = list
            .iter()
            .skip_while(|message| message.id != id)
            .nth(1)
            .or_else(|| list.iter().rev().find(|message| message.id != id))
            .map(|message| message.id);
        self.moved.update(|moved| {
            moved.insert(id, folder);
        });
        self.selected.set(next);
    }
}

/// A three-pane mail client: folders, the message list and the reader, with draggable seams.
#[component]
pub fn MailBlock() -> impl IntoView {
    install_stylesheet("block-mail", CSS);
    provide_local_context(Mailbox {
        folder: RwSignal::new_local("inbox".to_owned()),
        selected: RwSignal::new_local(Some(1)),
        unread: RwSignal::new_local(UNREAD.iter().copied().filter(|id| *id != 1).collect()),
        moved: RwSignal::new_local(BTreeMap::new()),
    });

    view! {
        box(class = "mail") {
            ResizablePanelGroup(label = "Mail") {
                ResizablePanel(default_size = 20.0, min_size = 15.0, max_size = 28.0) {
                    Folders()
                }
                ResizableHandle(label = "Resize folders")
                ResizablePanel(default_size = 34.0, min_size = 26.0) {
                    MessageList()
                }
                ResizableHandle(with_handle = true, label = "Resize message list")
                ResizablePanel(default_size = 46.0, min_size = 30.0) {
                    Reader()
                }
            }
        }
    }
}
