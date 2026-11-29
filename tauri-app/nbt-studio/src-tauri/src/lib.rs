mod commands;
mod model;
mod updater;

use commands::AppState;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::open_file,
            commands::close_document,
            commands::get_doc_info,
            commands::get_root,
            commands::get_children_cmd,
            commands::set_value,
            commands::rename_tag,
            commands::add_child,
            commands::delete_tag,
            commands::delete_tags,
            commands::set_values,
            commands::move_tags,
            commands::move_tag_cmd,
            commands::move_child,
            commands::duplicate_tag,
            commands::list_recent_files,
            commands::push_recent_file,
            commands::clear_recent_files,
            commands::check_update,
            commands::get_app_version,
            commands::get_snbt,
            commands::edit_snbt,
            commands::paste_snbt,
            commands::get_array_slice,
            commands::set_array_element,
            commands::search,
            commands::undo_cmd,
            commands::redo_cmd,
            commands::save_document_cmd,
            commands::save_as_document,
            commands::region_load_chunk,
            commands::region_add_chunk,
            commands::region_remove_chunk,
            commands::region_move_chunk,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NBT Studio");
}
