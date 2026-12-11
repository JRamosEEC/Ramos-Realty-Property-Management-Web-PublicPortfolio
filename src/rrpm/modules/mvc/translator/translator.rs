#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct TranslationNamespace(pub std::sync::Arc<str>);
impl AsRef<str> for TranslationNamespace {
    fn as_ref(&self) -> &str {
        self.0.as_ref()
    }
}
impl std::borrow::Borrow<str> for TranslationNamespace {
    fn borrow(&self) -> &str {
        self.0.as_ref()
    }
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct TranslationTag(pub std::sync::Arc<str>);
impl AsRef<str> for TranslationTag {
    fn as_ref(&self) -> &str {
        self.0.as_ref()
    }
}
impl std::borrow::Borrow<str> for TranslationTag {
    fn borrow(&self) -> &str {
        self.0.as_ref()
    }
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct TranslationContent(pub Option<std::sync::Arc<str>>);

#[derive(Debug)]
pub struct TranslationIdentity {
    namespace: TranslationNamespace,
    tag: TranslationTag,
    content: TranslationContent
}
impl TranslationIdentity {
    pub fn new(namespace: TranslationNamespace, tag: TranslationTag) -> Self {
        return TranslationIdentity {
            namespace: namespace,
            tag: tag,
            content: TranslationContent(None)
        }
    }

    pub fn get_content(&self) -> &TranslationContent {
        return &self.content;
    }

    pub fn set_content(&mut self, content: &str) {
        self.content = TranslationContent(Some(std::sync::Arc::from(content)));
    }
}

#[derive(Debug)]
pub struct TranslationStore {
    container: std::collections::HashMap<TranslationNamespace, std::collections::HashMap<TranslationTag, TranslationIdentity>>
}
impl TranslationStore {
    pub fn new() -> Self {
        return TranslationStore {
            container: std::collections::HashMap::new()
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&TranslationNamespace, &std::collections::HashMap<TranslationTag, TranslationIdentity>)> {
        self.container.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&TranslationNamespace, &mut std::collections::HashMap<TranslationTag, TranslationIdentity>)> {
        self.container.iter_mut()
    }

    pub fn len(&self) -> usize {
        self.container.len()
    }

    pub fn is_empty(&self) -> bool {
        self.container.is_empty()
    }

    pub fn add_translation(&mut self, translation: TranslationIdentity) {
        self.container.entry(translation.namespace.clone()).or_default().insert(translation.tag.clone(), translation);
    }

    pub fn get_translation(&self, namespace: &str, tag: &str) -> Option<&TranslationIdentity> {
        return self.container.get(namespace).and_then(|tags| tags.get(tag));
    }

    pub fn get_translation_mut(&mut self, namespace: &str, tag: &str) -> Option<&mut TranslationIdentity> {
        return self.container.get_mut(namespace).and_then(|tags| tags.get_mut(tag));
    }

    //pub fn to_json(&self) -> serde_json::Value {
    //    let mut namespaces = serde_json::Map::new();
    //    for ((namespace, tag), translation) in &self.container {
    //        let namespace_name = namespace.0.to_string();
    //        let tag_name = tag.0.to_string();
    //        let content = translation.content.0.as_deref().unwrap_or(tag.0.as_ref());

    //        let namespace_entry = namespaces.entry(namespace_name).or_insert_with(|| {
    //            return serde_json::Value::Object(serde_json::Map::new());
    //        });

    //        if let serde_json::Value::Object(tags) = namespace_entry {
    //            tags.insert(tag_name, serde_json::Value::String(content.to_string()));
    //        }
    //    }
    //    return serde_json::Value::Object(serde_json::Map::from_iter([
    //        ("translations".to_string(), serde_json::Value::Object(namespaces)),
    //    ]));
    //}
}
