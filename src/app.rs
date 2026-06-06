//! Application state and navigation over the scanned tree.

use crate::scan::Tree;

pub struct App {
    pub tree: Tree,
    /// Arena id of the directory currently being viewed.
    pub current: usize,
    /// Index of the highlighted row within the current directory's children.
    pub selected: usize,
    pub should_quit: bool,
}

impl App {
    pub fn new(tree: Tree) -> Self {
        let current = tree.root;
        App {
            tree,
            current,
            selected: 0,
            should_quit: false,
        }
    }

    /// Child node ids of the current directory (already sorted largest first).
    pub fn children(&self) -> &[usize] {
        &self.tree.nodes[self.current].children
    }

    fn selected_child(&self) -> Option<usize> {
        self.children().get(self.selected).copied()
    }

    pub fn move_down(&mut self) {
        let len = self.children().len();
        if len > 0 && self.selected + 1 < len {
            self.selected += 1;
        }
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn jump_top(&mut self) {
        self.selected = 0;
    }

    pub fn jump_bottom(&mut self) {
        let len = self.children().len();
        self.selected = len.saturating_sub(1);
    }

    /// Drill into the highlighted directory.
    pub fn enter(&mut self) {
        if let Some(child) = self.selected_child() {
            if self.tree.nodes[child].is_dir {
                self.current = child;
                self.selected = 0;
            }
        }
    }

    /// Go back up to the parent directory, re-selecting the directory we came from.
    pub fn go_up(&mut self) {
        if let Some(parent) = self.tree.nodes[self.current].parent {
            let prev = self.current;
            self.current = parent;
            self.selected = self.tree.nodes[parent]
                .children
                .iter()
                .position(|&c| c == prev)
                .unwrap_or(0);
        }
    }
}
