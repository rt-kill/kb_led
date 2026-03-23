use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(about = "Control Framework keyboard LEDs", name = "kb_led", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Set LED color for a key, range, or all
    Set {
        /// Key name, index, range (a-z, 0..=13), or "all"
        target: String,
        /// Color: ff0000, #ff0000, 255,0,0, or name (red, green, blue, white, off)
        color: String,
    },
    /// Clear LED override(s)
    Clear {
        /// Key name, index, range, or "all" (default: all)
        target: Option<String>,
    },
    /// Toggle LED(s) on/off
    Toggle {
        /// Key name, index, range, or "all" (default: all)
        target: Option<String>,
    },
    /// Enable LED override(s)
    Enable {
        /// Key name, index, range, or "all" (default: all)
        target: Option<String>,
    },
    /// Disable LED override(s)
    Disable {
        /// Key name, index, range, or "all" (default: all)
        target: Option<String>,
    },
    /// List key names and their LED indices
    List,
}
