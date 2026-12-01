use super::ThemeMode;
use super::utils;
use crate::model::AppItem;
use async_graphql::{ID, Object};
use std::collections::HashMap;
use std::str::FromStr;

pub(in super::super) struct AppConfig {
    pub theme_mode: ThemeMode,
    pub notification: bool,
    pub note_path: String,
}

#[Object]
impl AppConfig {
    async fn id(&self) -> ID {
        ID::from("app_config")
    }
    async fn theme_mode(&self) -> ThemeMode {
        self.theme_mode
    }
    async fn notification(&self) -> bool {
        self.notification
    }
    async fn note_path(&self) -> &String {
        &self.note_path
    }
}

impl AppConfig {
    pub(in super::super) fn from_items(list: Vec<AppItem>) -> Self {
        let map: HashMap<String, Option<String>> = list
            .into_iter()
            .map(|item| (item.key, item.value))
            .collect();

        let theme_mode = match map.get("theme_mode") {
            Some(Some(v)) => ThemeMode::from_str(v).unwrap_or_default(),
            _ => ThemeMode::default(),
        };
        let notification = utils::parse_bool(&map, "notification", false);
        let note_path = utils::parse_str_or_empty(&map, "note_path");

        Self {
            theme_mode,
            notification,
            note_path,
        }
    }
}
