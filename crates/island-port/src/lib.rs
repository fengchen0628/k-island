//! k-island 移植层：从 xiaotang-daozai（MIT）移植的纯逻辑模块。
//!
//! 约定：
//! - 本 crate 不依赖 GPUI / egui，只依赖基础库，便于单独测试与后续复用；
//! - 移植文件保留原实现，文件头标注 `Ported from xiaotang-daozai (MIT)`，归属见仓库根 `NOTICE`。

// 移植阶段：部分类型与函数尚未被宿主调用，先允许未使用告警。
#![allow(dead_code)]

pub mod calendar;
pub mod locale;
pub mod local_calendar;
pub mod lunar_calendar;
pub mod mail;
pub mod mail_format;
pub mod mail_manage;
pub mod mail_privacy;
pub mod meeting_link;
pub mod messenger;
pub mod model;
pub mod otp;
pub mod quota;
pub mod qweather;
pub mod resources;
pub mod weather;

#[cfg(test)]
pub mod ui_tests;
