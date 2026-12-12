//! `baylee-mcp-codex`: the operator's Ranked MCP controller that starts the
//! official Codex client as an MCP client of one seat
//! (`docs/llm-seat.md` §"Ranked MCP controller").

fn main() -> std::process::ExitCode {
    baylee_seat::mcp_codex::main()
}
