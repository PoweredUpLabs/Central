//! Shell integration tests that require the AI plugin (`plugin-ai` feature).

#[path = "suite/agt_cmd_210_207.rs"]
mod agt_cmd_210_207;
#[path = "suite/agt_obj_210_503.rs"]
mod agt_obj_210_503;
#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;
#[path = "suite/shl_chn_120_201.rs"]
mod shl_chn_120_201;
#[path = "suite/shl_spc_210_101.rs"]
mod shl_spc_210_101;
#[path = "suite/shl_spc_210_201.rs"]
mod shl_spc_210_201;
#[path = "suite/shl_spc_210_202.rs"]
mod shl_spc_210_202;
#[path = "suite/shl_top_150_201.rs"]
mod shl_top_150_201;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [target, case]
            if target == "shl_top_150_201"
                && case == "shl_top_150_201_central_talk_drawer_toggle" =>
        {
            shl_top_150_201::shl_top_150_201_central_talk_drawer_toggle()
        }
        [target, case]
            if target == "shl_chn_120_201" && case == "shl_chn_120_201_pepper_hq_pin" =>
        {
            shl_chn_120_201::shl_chn_120_201_pepper_hq_pin()
        }
        [target, case]
            if target == "shl_spc_210_101"
                && case == "shl_spc_210_101_agents_section_lists_system_agents" =>
        {
            shl_spc_210_101::shl_spc_210_101_agents_section_lists_system_agents()
        }
        [target, case]
            if target == "shl_spc_210_201"
                && case == "shl_spc_210_201_click_agent_opens_agent_chat" =>
        {
            shl_spc_210_201::shl_spc_210_201_click_agent_opens_agent_chat()
        }
        [target, case]
            if target == "shl_spc_210_202"
                && case == "shl_spc_210_202_new_agent_creates_system_agent" =>
        {
            shl_spc_210_202::shl_spc_210_202_new_agent_creates_system_agent()
        }
        [target, case]
            if target == "agt_cmd_210_207"
                && case == "agt_cmd_210_207_ai_surfaces_absent_until_turned_on" =>
        {
            agt_cmd_210_207::agt_cmd_210_207_ai_surfaces_absent_until_turned_on()
        }
        [target, case]
            if target == "agt_obj_210_503"
                && case == "agt_obj_210_503_create_and_bulk_edit_in_invited_space" =>
        {
            agt_obj_210_503::agt_obj_210_503_create_and_bulk_edit_in_invited_space()
        }
        other => panic!("unknown plugin_ai test {other:?}"),
    }
}
