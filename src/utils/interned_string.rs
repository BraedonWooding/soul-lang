use std::ptr;

// Every interned string is identified by it's unique ID.
// This allows comparisons to be done by id rather than by content,
// which is signifcantly faster.  It's ID is actually just the pointer
// to the string.
use papaya::{HashMap, OccupiedError};

#[repr(transparent)]
#[derive(Debug, Clone, Copy)]
pub struct InternedString(&'static str);

impl PartialEq for InternedString {
    fn eq(&self, other: &Self) -> bool {
        // Compare by pointer address, we can always presume that
        // a comparison to an interned string is only equal if the pointers are the same.
        std::ptr::eq(self.0, other.0)
    }
}

impl PartialEq<str> for InternedString {
    fn eq(&self, other: &str) -> bool {
        // String equality
        self.0 == other
    }
}

impl PartialEq<String> for InternedString {
    fn eq(&self, other: &String) -> bool {
        // String equality
        self.0 == other
    }
}

impl Eq for InternedString {}

// An interned string table needs to be "global" so that all concurrent
// parsers & lexers can access the same table.
pub struct InternedStringTable<'a> {
    table: HashMap<&'a str, InternedString>,
}

impl<'a> InternedStringTable<'a> {
    pub fn new() -> Self {
        InternedStringTable {
            table: HashMap::new(),
        }
    }

    pub fn intern(&mut self, s: &str) -> InternedString {
        // Note: it would be nice to just do get_or_insert here
        // but we want to avoid the allocation every time which we would need to do.
        // Sadly this could result in us still doing the allocation under a heavy write load
        // but it's atleast better than always doing it.
        let table = self.table.pin();
        if let Some(&interned) = table.get(s) {
            interned
        } else {
            let interned = Box::leak(Box::from(s));
            let result = table.try_insert(interned, InternedString(interned));
            *match result {
                Ok(inserted) => inserted,
                Err(OccupiedError {
                    current,
                    not_inserted,
                }) => {
                    // Note: that we can't drop "interned" here because the lifetimes are too wrapped to the table
                    // but since it wasn't inserted we can and should safely drop it.  So we instead can just drop
                    // it through it's not_inserted value.
                    // We could use Box::from_raw, but this just seems as clean.
                    unsafe { ptr::drop_in_place(not_inserted.0 as *const str as *mut str) };
                    current
                }
            }
        }
    }

    pub fn contains(&self, s: &str) -> bool {
        self.table.pin().contains_key(s)
    }
}

// Note: this is only safe if the owner of the interned string drops this and it is guaranteed
// that no more references to interned strings exist.
impl Drop for InternedStringTable<'_> {
    fn drop(&mut self) {
        // We have to dispose of all the interned strings
        for (_, interned) in self.table.pin().iter() {
            drop(unsafe { Box::from_raw(interned.0 as *const str as *mut str) });
        }
        self.table.pin().clear();
    }
}
