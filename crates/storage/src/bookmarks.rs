// Bookmark Management
// Supports: CRUD, folders, search, sort, import/export

use serde::{Serialize, Deserialize};
use std::time::SystemTime;
use std::collections::HashMap;

/// A bookmark entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: Option<u64>,
    pub title: String,
    pub url: String,
    pub folder: String,
    pub position: u32,
    pub created_at: SystemTime,
    pub last_visited: Option<SystemTime>,
}

/// A bookmark folder
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkFolder {
    pub name: String,
    pub parent_folder: Option<String>,
    pub created_at: SystemTime,
}

/// Bookmark manager
pub struct BookmarkManager {
    bookmarks: Vec<Bookmark>,
    folders: Vec<BookmarkFolder>,
    next_id: u64,
}

impl BookmarkManager {
    pub fn new() -> Self {
        let mut mgr = BookmarkManager {
            bookmarks: Vec::new(),
            folders: vec![
                BookmarkFolder {
                    name: "Default".to_string(),
                    parent_folder: None,
                    created_at: SystemTime::now(),
                },
                BookmarkFolder {
                    name: "Bookmarks Bar".to_string(),
                    parent_folder: None,
                    created_at: SystemTime::now(),
                },
            ],
            next_id: 1,
        };
        mgr
    }

    // ============================================================
    // Bookmarks CRUD
    // ============================================================

    /// Add a bookmark
    pub fn add(&mut self, title: &str, url: &str, folder: &str) -> Bookmark {
        // Ensure folder exists
        if !self.folders.iter().any(|f| f.name == folder) {
            self.create_folder(folder, None);
        }
        
        let position = self.bookmarks.iter()
            .filter(|b| b.folder == folder)
            .count() as u32;
        
        let bookmark = Bookmark {
            id: Some(self.next_id),
            title: title.to_string(),
            url: url.to_string(),
            folder: folder.to_string(),
            position,
            created_at: SystemTime::now(),
            last_visited: None,
        };
        self.next_id += 1;
        self.bookmarks.push(bookmark.clone());
        bookmark
    }

    /// Get all bookmarks
    pub fn get_all(&self) -> &[Bookmark] {
        &self.bookmarks
    }

    /// Get bookmarks in a folder
    pub fn get_by_folder(&self, folder: &str) -> Vec<&Bookmark> {
        let mut results: Vec<&Bookmark> = self.bookmarks.iter()
            .filter(|b| b.folder == folder)
            .collect();
        results.sort_by_key(|b| b.position);
        results
    }

    /// Get a bookmark by ID
    pub fn get_by_id(&self, id: u64) -> Option<&Bookmark> {
        self.bookmarks.iter().find(|b| b.id == Some(id))
    }

    /// Rename a bookmark
    pub fn rename(&mut self, id: u64, new_title: &str) -> bool {
        if let Some(bookmark) = self.bookmarks.iter_mut().find(|b| b.id == Some(id)) {
            bookmark.title = new_title.to_string();
            true
        } else {
            false
        }
    }

    /// Move a bookmark to a different folder
    pub fn move_to_folder(&mut self, id: u64, new_folder: &str) -> bool {
        // Ensure target folder exists
        if !self.folders.iter().any(|f| f.name == new_folder) {
            self.create_folder(new_folder, None);
        }
        
        if let Some(bookmark) = self.bookmarks.iter_mut().find(|b| b.id == Some(id)) {
            bookmark.folder = new_folder.to_string();
            
            // Update position
            let new_pos = self.bookmarks.iter()
                .filter(|b| b.folder == new_folder && b.id != Some(id))
                .count() as u32;
            bookmark.position = new_pos;
            true
        } else {
            false
        }
    }

    /// Update bookmark URL
    pub fn update_url(&mut self, id: u64, new_url: &str) -> bool {
        if let Some(bookmark) = self.bookmarks.iter_mut().find(|b| b.id == Some(id)) {
            bookmark.url = new_url.to_string();
            true
        } else {
            false
        }
    }

    /// Record a visit to a bookmark
    pub fn record_visit(&mut self, id: u64) {
        if let Some(bookmark) = self.bookmarks.iter_mut().find(|b| b.id == Some(id)) {
            bookmark.last_visited = Some(SystemTime::now());
        }
    }

    /// Remove a bookmark
    pub fn remove(&mut self, id: u64) -> bool {
        let len_before = self.bookmarks.len();
        self.bookmarks.retain(|b| b.id != Some(id));
        self.bookmarks.len() < len_before
    }

    /// Search bookmarks
    pub fn search(&self, query: &str) -> Vec<&Bookmark> {
        let query = query.to_lowercase();
        let mut results: Vec<&Bookmark> = self.bookmarks.iter()
            .filter(|b| {
                b.title.to_lowercase().contains(&query)
                || b.url.to_lowercase().contains(&query)
            })
            .collect();
        results.sort_by_key(|b| b.position);
        results
    }

    /// Sort bookmarks in a folder
    pub fn sort_by_title(&mut self, folder: &str) {
        let mut folder_bookmarks: Vec<(usize, Bookmark)> = self.bookmarks.iter()
            .enumerate()
            .filter(|(_, b)| b.folder == folder)
            .map(|(i, b)| (i, b.clone()))
            .collect();
        
        folder_bookmarks.sort_by(|a, b| a.1.title.cmp(&b.1.title));
        
        for (new_pos, (orig_idx, _)) in folder_bookmarks.iter().enumerate() {
            self.bookmarks[*orig_idx].position = new_pos as u32;
        }
    }

    /// Sort bookmarks by date
    pub fn sort_by_date(&mut self, folder: &str) {
        let mut folder_bookmarks: Vec<(usize, Bookmark)> = self.bookmarks.iter()
            .enumerate()
            .filter(|(_, b)| b.folder == folder)
            .map(|(i, b)| (i, b.clone()))
            .collect();
        
        folder_bookmarks.sort_by(|a, b| b.1.created_at.cmp(&a.1.created_at));
        
        for (new_pos, (orig_idx, _)) in folder_bookmarks.iter().enumerate() {
            self.bookmarks[*orig_idx].position = new_pos as u32;
        }
    }

    // ============================================================
    // Folder Management
    // ============================================================

    /// Create a new folder
    pub fn create_folder(&mut self, name: &str, parent: Option<&str>) -> bool {
        if self.folders.iter().any(|f| f.name == name) {
            return false; // Folder already exists
        }
        
        self.folders.push(BookmarkFolder {
            name: name.to_string(),
            parent_folder: parent.map(|s| s.to_string()),
            created_at: SystemTime::now(),
        });
        true
    }

    /// Delete a folder and optionally its contents
    pub fn delete_folder(&mut self, name: &str, delete_contents: bool) -> bool {
        if name == "Default" || name == "Bookmarks Bar" {
            return false; // Cannot delete default folders
        }
        
        if delete_contents {
            self.bookmarks.retain(|b| b.folder != name);
        } else {
            // Move bookmarks to Default folder
            for bookmark in self.bookmarks.iter_mut() {
                if bookmark.folder == name {
                    bookmark.folder = "Default".to_string();
                }
            }
        }
        
        let len_before = self.folders.len();
        self.folders.retain(|f| f.name != name);
        self.folders.len() < len_before
    }

    /// Rename a folder
    pub fn rename_folder(&mut self, old_name: &str, new_name: &str) -> bool {
        if old_name == "Default" || old_name == "Bookmarks Bar" {
            return false;
        }
        
        if self.folders.iter().any(|f| f.name == new_name) {
            return false; // New name already exists
        }
        
        // Rename folder
        if let Some(folder) = self.folders.iter_mut().find(|f| f.name == old_name) {
            folder.name = new_name.to_string();
        } else {
            return false;
        }
        
        // Update bookmarks in this folder
        for bookmark in self.bookmarks.iter_mut() {
            if bookmark.folder == old_name {
                bookmark.folder = new_name.to_string();
            }
        }
        
        true
    }

    /// Get all folders
    pub fn get_folders(&self) -> &[BookmarkFolder] {
        &self.folders
    }

    /// Get folder by name
    pub fn get_folder(&self, name: &str) -> Option<&BookmarkFolder> {
        self.folders.iter().find(|f| f.name == name)
    }

    // ============================================================
    // Export / Import
    // ============================================================

    /// Export all bookmarks as JSON
    pub fn to_json(&self) -> String {
        let export = serde_json::json!({
            "folders": self.folders.iter().map(|f| serde_json::json!({
                "name": f.name,
                "parent": f.parent_folder,
            })).collect::<Vec<_>>(),
            "bookmarks": self.bookmarks.iter().map(|b| serde_json::json!({
                "id": b.id,
                "title": b.title,
                "url": b.url,
                "folder": b.folder,
                "position": b.position,
            })).collect::<Vec<_>>(),
        });
        serde_json::to_string_pretty(&export).unwrap_or_else(|_| "{}".to_string())
    }

    /// Get bookmark count
    pub fn count(&self) -> usize {
        self.bookmarks.len()
    }

    /// Get folder count
    pub fn folder_count(&self) -> usize {
        self.folders.len()
    }
}

impl Default for BookmarkManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_bookmark() {
        let mut mgr = BookmarkManager::new();
        let bm = mgr.add("Test", "http://example.com", "Default");
        assert_eq!(bm.title, "Test");
        assert_eq!(mgr.count(), 1);
    }

    #[test]
    fn test_rename_bookmark() {
        let mut mgr = BookmarkManager::new();
        mgr.add("Old", "http://example.com", "Default");
        assert!(mgr.rename(1, "New"));
        assert_eq!(mgr.get_by_id(1).unwrap().title, "New");
    }

    #[test]
    fn test_move_to_folder() {
        let mut mgr = BookmarkManager::new();
        mgr.add("Test", "http://example.com", "Default");
        assert!(mgr.move_to_folder(1, "Work"));
        assert_eq!(mgr.get_by_id(1).unwrap().folder, "Work");
    }

    #[test]
    fn test_create_and_delete_folder() {
        let mut mgr = BookmarkManager::new();
        assert!(mgr.create_folder("Work", None));
        assert_eq!(mgr.folder_count(), 3); // Default + Bookmarks Bar + Work
        
        assert!(mgr.delete_folder("Work", true));
        assert_eq!(mgr.folder_count(), 2);
    }

    #[test]
    fn test_rename_folder() {
        let mut mgr = BookmarkManager::new();
        mgr.create_folder("OldName", None);
        mgr.add("Test", "http://example.com", "OldName");
        
        assert!(mgr.rename_folder("OldName", "NewName"));
        assert_eq!(mgr.get_by_id(1).unwrap().folder, "NewName");
    }

    #[test]
    fn test_search() {
        let mut mgr = BookmarkManager::new();
        mgr.add("Rust Docs", "https://doc.rust-lang.org", "Default");
        mgr.add("Python Docs", "https://docs.python.org", "Default");
        
        let results = mgr.search("rust");
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_sort() {
        let mut mgr = BookmarkManager::new();
        mgr.add("B", "http://b.com", "Default");
        mgr.add("A", "http://a.com", "Default");
        mgr.add("C", "http://c.com", "Default");
        
        mgr.sort_by_title("Default");
        let sorted = mgr.get_by_folder("Default");
        assert_eq!(sorted[0].title, "A");
        assert_eq!(sorted[1].title, "B");
        assert_eq!(sorted[2].title, "C");
    }
}
