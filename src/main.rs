use nu_cli::gather_parent_env_vars;
use nu_cmd_lang::create_default_context;
use nu_command::add_shell_command_context;
use nu_engine::eval_block;
use nu_protocol::debugger::WithoutDebug;
use nu_protocol::engine::{EngineState, Stack, StateWorkingSet};
use nu_protocol::{PipelineData, ShellError};
use nu_std::load_standard_library;

fn execute_block(
    engine_state: &mut EngineState,
    mut stack: &mut Stack,
    code: &str,
) -> Result<PipelineData, ShellError> {
    let mut working_set = StateWorkingSet::new(&engine_state);
    let block = nu_parser::parse(&mut working_set, None, code.as_bytes(), false);

    if !working_set.parse_errors.is_empty() {
        println!("{code}\n{:#?}", working_set.parse_errors);
    }

    engine_state.merge_delta(working_set.render())?;

    eval_block::<WithoutDebug>(&engine_state, &mut stack, &block, PipelineData::empty())
        .map(|r| r.body)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Init
    let mut engine_state = create_default_context();
    engine_state = add_shell_command_context(engine_state);
    engine_state.is_interactive = true;
    let delta = {
        let mut working_set = nu_protocol::engine::StateWorkingSet::new(&engine_state);
        working_set.add_decl(Box::new(nu_cli::NuHighlight));
        working_set.add_decl(Box::new(nu_cli::Print));
        working_set.render()
    };
    engine_state.merge_delta(delta)?;
    load_standard_library(&mut engine_state)?;
    let init_cwd = std::env::current_dir()?;
    gather_parent_env_vars(&mut engine_state, init_cwd.as_ref());

    // Execute code
    let mut stack = Stack::new();

    // It's OK
    execute_block(&mut engine_state, &mut stack, "let a = 1")?;
    execute_block(
        &mut engine_state,
        &mut stack,
        r#"
        use std/assert
        assert (($a + 1) == 2)
    "#,
    )?;

    // It's Ok
    let value = execute_block(
        &mut engine_state,
        &mut stack,
        r#"
            stor create -t log -c {entry: str}
        "#,
    )?;
    println!("{value:#?}");

    // Error: no such table: log
    let value = execute_block(
        &mut engine_state,
        &mut stack,
        "stor insert -t log -d {entry: 'hi'}",
    )?;
    println!("{value:#?}");

    Ok(())
}
