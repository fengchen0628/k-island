//! 测试期间串行化会改写环境变量 / 文件系统的用例。
use std::sync::Mutex;

pub static ENV_LOCK: Mutex<()> = Mutex::new(());
