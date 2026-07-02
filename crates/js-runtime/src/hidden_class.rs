// ============================================================
// Hidden Classes (Maps/Shapes) + Inline Caching
//
// Each object has a hidden class recording its property layout.
// Inline caching avoids repeated property lookups by caching
// the hidden class + offset for fast O(1) access.
// ============================================================

/// Hidden class ID
pub type HiddenClassId = usize;

/// Property descriptor in a hidden class
#[derive(Debug, Clone)]
pub struct PropertyDescriptor {
    pub name: String,
    pub offset: usize, // Offset in the object's property array
    pub is_constant: bool,
}

/// Hidden class (Map/Shape) - describes object property layout
#[derive(Debug, Clone)]
pub struct HiddenClass {
    pub id: HiddenClassId,
    /// Ordered list of properties
    pub properties: Vec<PropertyDescriptor>,
    /// Parent hidden class (for transition chains)
    pub parent: Option<HiddenClassId>,
    /// Number of properties
    pub property_count: usize,
}

/// Hidden class store - manages all hidden classes
pub struct HiddenClassStore {
    classes: Vec<HiddenClass>,
    next_id: HiddenClassId,
}

impl HiddenClassStore {
    pub fn new() -> Self {
        let root = HiddenClass {
            id: 0,
            properties: Vec::new(),
            parent: None,
            property_count: 0,
        };
        HiddenClassStore {
            classes: vec![root],
            next_id: 1,
        }
    }

    /// Create a new hidden class by adding a property (transition)
    pub fn add_property(&mut self, parent_id: HiddenClassId, name: &str) -> HiddenClassId {
        let parent = &self.classes[parent_id];

        // Check if this transition already exists
        for class in &self.classes {
            if class.parent == Some(parent_id) {
                if let Some(last) = class.properties.last() {
                    if last.name == name {
                        return class.id; // Reuse existing transition
                    }
                }
            }
        }

        // Create new hidden class via transition
        let mut new_props = parent.properties.clone();
        new_props.push(PropertyDescriptor {
            name: name.to_string(),
            offset: parent.property_count,
            is_constant: false,
        });

        let id = self.next_id;
        self.next_id += 1;

        self.classes.push(HiddenClass {
            id,
            properties: new_props,
            parent: Some(parent_id),
            property_count: parent.property_count + 1,
        });

        id
    }

    /// Get a hidden class by ID
    pub fn get(&self, id: HiddenClassId) -> Option<&HiddenClass> {
        self.classes.get(id)
    }

    /// Get the root hidden class (empty object)
    pub fn root_id(&self) -> HiddenClassId {
        0
    }
}

/// Inline cache entry for fast property access
#[derive(Debug, Clone)]
pub struct InlineCache {
    /// Last seen hidden class ID
    pub cached_class: Option<HiddenClassId>,
    /// Cached property offset
    pub cached_offset: Option<usize>,
    /// Hit/miss counters for optimization decisions
    pub hits: u64,
    pub misses: u64,
}

impl InlineCache {
    pub fn new() -> Self {
        InlineCache {
            cached_class: None,
            cached_offset: None,
            hits: 0,
            misses: 0,
        }
    }

    /// Try to access a property using the cache
    pub fn try_access(&mut self, class_id: HiddenClassId, class: &HiddenClass,
                      property_name: &str, properties: &[super::JSValue])
                      -> Option<super::JSValue> {
        // Cache hit: same hidden class
        if self.cached_class == Some(class_id) {
            if let Some(offset) = self.cached_offset {
                self.hits += 1;
                return properties.get(offset).cloned();
            }
        }

        // Cache miss: need to look up
        self.misses += 1;
        for prop in &class.properties {
            if prop.name == property_name {
                // Update cache
                self.cached_class = Some(class_id);
                self.cached_offset = Some(prop.offset);
                return properties.get(prop.offset).cloned();
            }
        }

        None // Property not found
    }

    /// Get cache hit rate
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 { 0.0 } else { self.hits as f64 / total as f64 }
    }
}

impl Default for InlineCache {
    fn default() -> Self {
        Self::new()
    }
}
