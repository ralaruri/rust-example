//! A tiny inverted index: maps each word to the documents (and positions) it appears in.

use std::collections::{BTreeMap, BTreeSet};

// External crate, installed with `cargo add unicode-segmentation`.
// It splits text into words correctly for any language, not just ASCII.
use unicode_segmentation::UnicodeSegmentation;

type DocId = usize;

/// word -> (doc id -> positions of the word in that doc)
#[derive(Default)]
struct InvertedIndex {
    postings: BTreeMap<String, BTreeMap<DocId, Vec<usize>>>,
    docs: Vec<String>,
}

impl InvertedIndex {
    fn new() -> Self {
        Self::default()
    }

    /// Lowercase and split text into words.
    fn tokenize(text: &str) -> Vec<String> {
        text.unicode_words().map(|w| w.to_lowercase()).collect()
    }

    /// Add a document and return its id.
    fn add_document(&mut self, text: &str) -> DocId {
        let id = self.docs.len();
        self.docs.push(text.to_string());

        for (pos, word) in Self::tokenize(text).into_iter().enumerate() {
            self.postings
                .entry(word)
                .or_default()
                .entry(id)
                .or_default()
                .push(pos);
        }
        id
    }

    /// Documents containing ALL words of the query (AND search).
    fn search(&self, query: &str) -> BTreeSet<DocId> {
        let mut result: Option<BTreeSet<DocId>> = None;

        for word in Self::tokenize(query) {
            let docs: BTreeSet<DocId> = match self.postings.get(&word) {
                Some(map) => map.keys().copied().collect(),
                None => return BTreeSet::new(), // a word is missing -> no matches
            };
            result = Some(match result {
                None => docs,
                Some(prev) => prev.intersection(&docs).copied().collect(),
            });
        }
        result.unwrap_or_default()
    }

    fn print_index(&self) {
        for (word, docs) in &self.postings {
            let entries: Vec<String> = docs
                .iter()
                .map(|(doc, positions)| format!("doc{doc}@{positions:?}"))
                .collect();
            println!("  {word:<10} -> {}", entries.join(", "));
        }
    }
}

fn main() {
    let mut index = InvertedIndex::new();
    index.add_document("The quick brown fox jumps over the lazy dog");
    index.add_document("A quick brown dog outpaces a quick fox");
    index.add_document("Rust is fast, and Rust is fun!");

    println!("Inverted index:");
    index.print_index();

    // Search with queries from the command line, or use defaults.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let queries = if args.is_empty() {
        vec!["quick fox".to_string(), "rust".to_string(), "lazy cat".to_string()]
    } else {
        vec![args.join(" ")]
    };

    println!();
    for q in queries {
        let hits = index.search(&q);
        println!("search {q:?} -> {} match(es)", hits.len());
        for id in hits {
            println!("  [{id}] {}", index.docs[id]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_documents_with_all_words() {
        let mut idx = InvertedIndex::new();
        idx.add_document("hello world");
        idx.add_document("hello rust");
        assert_eq!(idx.search("hello"), BTreeSet::from([0, 1]));
        assert_eq!(idx.search("HELLO rust"), BTreeSet::from([1]));
        assert!(idx.search("missing").is_empty());
    }
}
