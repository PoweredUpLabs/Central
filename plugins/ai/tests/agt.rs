//! Grouped AGT UI tests for the AI plugin (`plugins/ai/ui/agt/`).

#[path = "suite/agt_cmd_010_001_central_talk.rs"]
mod agt_cmd_010_001_central_talk;
#[path = "suite/agt_cmd_110_201_stop_all.rs"]
mod agt_cmd_110_201_stop_all;
#[path = "suite/agt_cmd_110_202_front_desk.rs"]
mod agt_cmd_110_202_front_desk;
#[path = "suite/agt_cmd_210_201_multi.rs"]
mod agt_cmd_210_201_multi;
#[path = "suite/agt_cmd_210_202_background.rs"]
mod agt_cmd_210_202_background;
#[path = "suite/agt_cmd_210_203_procedural.rs"]
mod agt_cmd_210_203_procedural;
#[path = "suite/agt_cmd_210_204_device_picker.rs"]
mod agt_cmd_210_204_device_picker;
#[path = "suite/agt_cmd_210_205_run_trace.rs"]
mod agt_cmd_210_205_run_trace;
#[path = "suite/agt_cmd_210_208_waiting.rs"]
mod agt_cmd_210_208_waiting;
#[path = "suite/agt_cmd_210_501_context.rs"]
mod agt_cmd_210_501_context;
#[path = "suite/agt_cmd_220_201_schedules_list.rs"]
mod agt_cmd_220_201_schedules_list;
#[path = "suite/agt_cmd_230_101_board.rs"]
mod agt_cmd_230_101_board;
#[path = "suite/agt_cmd_310_101_agents_card.rs"]
mod agt_cmd_310_101_agents_card;
#[path = "suite/agt_cmd_310_103_usage.rs"]
mod agt_cmd_310_103_usage;
#[path = "suite/agt_cmd_310_201_local.rs"]
mod agt_cmd_310_201_local;
#[path = "suite/agt_cmd_320_201_front_chat.rs"]
mod agt_cmd_320_201_front_chat;
#[path = "suite/agt_prf_110_401_system.rs"]
mod agt_prf_110_401_system;
#[path = "suite/agt_prf_110_402_temperature.rs"]
mod agt_prf_110_402_temperature;
#[path = "suite/agt_prf_110_403_scoped.rs"]
mod agt_prf_110_403_scoped;
#[path = "suite/agt_prf_110_404_mcp.rs"]
mod agt_prf_110_404_mcp;
#[path = "suite/agt_prf_210_501_persistent.rs"]
mod agt_prf_210_501_persistent;
#[path = "suite/agt_prf_210_502_agent.rs"]
mod agt_prf_210_502_agent;
#[path = "suite/agt_prf_310_201_approval.rs"]
mod agt_prf_310_201_approval;
#[path = "suite/plg_cht_110_101_focus_badge.rs"]
mod plg_cht_110_101_focus_badge;
#[path = "suite/plg_cht_150_301_voice_bar.rs"]
mod plg_cht_150_301_voice_bar;
#[path = "suite/plg_cht_210_502_voice_loop.rs"]
mod plg_cht_210_502_voice_loop;
#[path = "suite/shl_cfl_410_501_conflict.rs"]
mod shl_cfl_410_501_conflict;

fn main() {
    let (target, case): (Option<String>, Option<String>) =
        match std::env::args().skip(1).collect::<Vec<_>>() {
            args if args.len() >= 2 => (Some(args[0].clone()), Some(args[1].clone())),
            args if args.len() == 1 => (Some(args[0].clone()), None),
            _ => (None, None),
        };
    match (target.as_deref(), case.as_deref()) {
        (Some("shl_cfl_410_501"), Some("shl_cfl_410_501_conflict_pick_winner_card")) => {
            shl_cfl_410_501_conflict::shl_cfl_410_501_conflict_pick_winner_card()
        }
        (Some("agt_cmd_210_201"), Some("agt_cmd_210_201_multi_agent_command_center")) => {
            agt_cmd_210_201_multi::agt_cmd_210_201_multi_agent_command_center()
        }
        (Some("agt_cmd_210_202"), Some("agt_cmd_210_202_background_task_monitor")) => {
            agt_cmd_210_202_background::agt_cmd_210_202_background_task_monitor()
        }
        (Some("agt_cmd_210_203"), Some("agt_cmd_210_203_procedural_memory_browser")) => {
            agt_cmd_210_203_procedural::agt_cmd_210_203_procedural_memory_browser()
        }
        (Some("agt_cmd_310_201"), Some("agt_cmd_310_201_local_gguf_model_manager")) => {
            agt_cmd_310_201_local::agt_cmd_310_201_local_gguf_model_manager()
        }
        (Some("agt_cmd_010_001"), Some("agt_cmd_010_001_central_talk_drawer_chrome")) => {
            agt_cmd_010_001_central_talk::agt_cmd_010_001_central_talk_drawer_chrome()
        }
        (Some("agt_cmd_210_501"), Some("agt_cmd_210_501_context_aware_chat")) => {
            agt_cmd_210_501_context::agt_cmd_210_501_context_aware_chat()
        }
        (Some("plg_cht_110_101"), Some("plg_cht_110_101_focus_audio_badge")) => {
            plg_cht_110_101_focus_badge::plg_cht_110_101_focus_audio_badge()
        }
        (Some("plg_cht_150_301"), Some("plg_cht_150_301_voice_control_bar")) => {
            plg_cht_150_301_voice_bar::plg_cht_150_301_voice_control_bar()
        }
        (Some("plg_cht_210_502"), Some("plg_cht_210_502_voice_turn_loop_ui")) => {
            plg_cht_210_502_voice_loop::plg_cht_210_502_voice_turn_loop_ui()
        }
        (Some("agt_prf_110_401"), Some("agt_prf_110_401_system_prompt_editor")) => {
            agt_prf_110_401_system::agt_prf_110_401_system_prompt_editor()
        }
        (Some("agt_prf_110_402"), Some("agt_prf_110_402_temperature_and_routing")) => {
            agt_prf_110_402_temperature::agt_prf_110_402_temperature_and_routing()
        }
        (Some("agt_prf_110_403"), Some("agt_prf_110_403_scoped_space_memory_lock")) => {
            agt_prf_110_403_scoped::agt_prf_110_403_scoped_space_memory_lock()
        }
        (Some("agt_prf_110_404"), Some("agt_prf_110_404_mcp_tool_grant_checkboxes")) => {
            agt_prf_110_404_mcp::agt_prf_110_404_mcp_tool_grant_checkboxes()
        }
        (Some("agt_prf_310_201"), Some("agt_prf_310_201_approval_card")) => {
            agt_prf_310_201_approval::agt_prf_310_201_approval_card()
        }
        (Some("agt_cmd_210_208"), Some("agt_cmd_210_208_waiting_on_you")) => {
            agt_cmd_210_208_waiting::agt_cmd_210_208_waiting_on_you()
        }
        (Some("agt_cmd_210_204"), Some("agt_cmd_210_204_device_picker")) => {
            agt_cmd_210_204_device_picker::agt_cmd_210_204_device_picker()
        }
        (Some("agt_cmd_220_201"), Some("agt_cmd_220_201_schedules_list")) => {
            agt_cmd_220_201_schedules_list::agt_cmd_220_201_schedules_list()
        }
        (Some("agt_cmd_110_201"), Some("agt_cmd_110_201_stop_all")) => {
            agt_cmd_110_201_stop_all::agt_cmd_110_201_stop_all()
        }
        (Some("agt_cmd_110_202"), Some("agt_cmd_110_202_front_desk_picker")) => {
            agt_cmd_110_202_front_desk::agt_cmd_110_202_front_desk_picker()
        }
        (Some("agt_cmd_230_101"), Some("agt_cmd_230_101_agent_task_board")) => {
            agt_cmd_230_101_board::agt_cmd_230_101_agent_task_board()
        }
        (Some("agt_cmd_310_101"), Some("agt_cmd_310_101_agents_card")) => {
            agt_cmd_310_101_agents_card::agt_cmd_310_101_agents_card()
        }
        (Some("agt_cmd_310_103"), Some("agt_cmd_310_103_usage_per_provider")) => {
            agt_cmd_310_103_usage::agt_cmd_310_103_usage_per_provider()
        }
        (Some("agt_cmd_320_201"), Some("agt_cmd_320_201_front_desk_chat")) => {
            agt_cmd_320_201_front_chat::agt_cmd_320_201_front_desk_chat()
        }
        (Some("agt_cmd_210_205"), Some("agt_cmd_210_205_run_trace_undo")) => {
            agt_cmd_210_205_run_trace::agt_cmd_210_205_run_trace_undo()
        }
        (Some("agt_prf_210_501"), Some("agt_prf_210_501_persistent_conversation_thread")) => {
            agt_prf_210_501_persistent::agt_prf_210_501_persistent_conversation_thread()
        }
        (Some("agt_prf_210_502"), Some("agt_prf_210_502_agent_to_agent_query_hooks")) => {
            agt_prf_210_502_agent::agt_prf_210_502_agent_to_agent_query_hooks()
        }
        // A plain `cargo test` passes no case: nothing to run, and that is not a failure.
        // Cases are run one per process with `agt <target> <case>`.
        (None, _) => {}
        (target, case) => panic!("unknown AGT test {target:?}::{case:?}"),
    }
}
