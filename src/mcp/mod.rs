//! MCP Server implementation for Solidgate SDK
//!
//! This module provides an MCP (Model Context Protocol) server that exposes
//! Solidgate payment gateway operations as tools.

mod tools;

pub use tools::SolidgateMcpServer;
