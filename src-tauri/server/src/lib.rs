// sqlx row mappings naturally produce wide tuples, and some repo writers take
// many columns as arguments; these style lints add no value here.
#![allow(clippy::type_complexity)]
#![allow(clippy::too_many_arguments)]

pub mod analytics;
pub mod api;
pub mod battles;
pub mod channel;
pub mod commission_wizard;
pub mod config;
pub mod coop;
pub mod db;
pub mod defence;
pub mod cutout;
pub mod depth;
pub mod digest;
pub mod embed;
pub mod error;
pub mod gazette;
pub mod geo;
pub mod lang;
pub mod logs;
pub mod models;
pub mod oauth;
pub mod push;
pub mod observability;
pub mod ask;
pub mod search;
pub mod services;
pub mod sheet;
pub mod runs;
pub mod runs_probe;
pub mod siege;
pub mod tale_covers;
pub mod slug;
pub mod studio;
pub mod tales;
pub mod telegram;
