#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use catpedigree::commands::breeding::*;
use catpedigree::commands::cats::*;
use catpedigree::commands::pedigree::*;
use catpedigree::db::connection::{open_pool, run_migrations};
use catpedigree::AppState;
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir().expect("no app data dir");
            std::fs::create_dir_all(&app_data_dir).expect("create app data dir");

            let db_path = app_data_dir.join("catpedigree.db");

            let pool = tauri::async_runtime::block_on(async {
                open_pool(&db_path).await.expect("open db pool")
            });

            tauri::async_runtime::block_on(async {
                run_migrations(&pool).await.expect("run migrations")
            });

            app.manage(AppState { pool });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            create_cat,
            get_cat,
            list_cats,
            update_cat,
            delete_cat,
            set_parents,
            get_pedigree,
            simulate_breeding,
            simulate_hypothetical,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
