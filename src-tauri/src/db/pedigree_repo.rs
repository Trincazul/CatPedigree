use sqlx::{Row, SqlitePool};

use crate::db::cats_repo::fetch_cat;
use crate::domain::Cat;
use crate::pedigree::tree::{PedigreeNode, PedigreeTree};
use crate::AppError;

pub async fn set_parents(
    pool: &SqlitePool,
    child_id: &str,
    sire_id: Option<&str>,
    dam_id: Option<&str>,
) -> Result<(), AppError> {
    fetch_cat(pool, child_id).await?;

    for (role, parent_opt) in [("sire", sire_id), ("dam", dam_id)] {
        if let Some(pid) = parent_opt {
            fetch_cat(pool, pid).await?;
            sqlx::query(
                "INSERT OR REPLACE INTO parentage (child_id, parent_id, parent_role) VALUES (?,?,?)",
            )
            .bind(child_id)
            .bind(pid)
            .bind(role)
            .execute(pool)
            .await?;
        } else {
            sqlx::query("DELETE FROM parentage WHERE child_id=? AND parent_role=?")
                .bind(child_id)
                .bind(role)
                .execute(pool)
                .await?;
        }
    }
    Ok(())
}

pub async fn fetch_parents(
    pool: &SqlitePool,
    child_id: &str,
) -> Result<(Option<String>, Option<String>), AppError> {
    let rows = sqlx::query(
        "SELECT parent_id, parent_role FROM parentage WHERE child_id = ?",
    )
    .bind(child_id)
    .fetch_all(pool)
    .await?;

    let mut sire: Option<String> = None;
    let mut dam: Option<String> = None;
    for row in rows {
        let pid: String = row.try_get("parent_id").map_err(|e| AppError::Internal(e.to_string()))?;
        let role: String = row.try_get("parent_role").map_err(|e| AppError::Internal(e.to_string()))?;
        match role.as_str() {
            "sire" => sire = Some(pid),
            "dam" => dam = Some(pid),
            _ => {}
        }
    }
    Ok((sire, dam))
}

/// Recursive async tree builder. Uses `Box::pin` to satisfy the Rust async recursion constraint.
pub async fn build_tree(
    pool: &SqlitePool,
    cat_id: &str,
    current_gen: u8,
    max_gen: u8,
) -> Result<PedigreeNode, AppError> {
    let cat = fetch_cat(pool, cat_id).await?;

    let (sire_opt, dam_opt) = if current_gen < max_gen {
        fetch_parents(pool, cat_id).await?
    } else {
        (None, None)
    };

    let sire_node = if let Some(sid) = sire_opt {
        let node = Box::pin(build_tree(pool, &sid, current_gen + 1, max_gen)).await?;
        Some(Box::new(node))
    } else {
        None
    };

    let dam_node = if let Some(did) = dam_opt {
        let node = Box::pin(build_tree(pool, &did, current_gen + 1, max_gen)).await?;
        Some(Box::new(node))
    } else {
        None
    };

    Ok(PedigreeNode { cat, generation: current_gen, sire: sire_node, dam: dam_node })
}

pub async fn get_pedigree(
    pool: &SqlitePool,
    cat_id: &str,
    generations: u8,
) -> Result<PedigreeTree, AppError> {
    if generations > 4 {
        return Err(AppError::Validation("máximo 4 gerações".into()));
    }
    let root = build_tree(pool, cat_id, 0, generations).await?;
    Ok(PedigreeTree { root, max_generations: generations })
}

pub async fn fetch_descendants(pool: &SqlitePool, ancestor_id: &str) -> Result<Vec<Cat>, AppError> {
    let rows = sqlx::query(
        r#"WITH RECURSIVE desc_tree(id) AS (
               SELECT child_id FROM parentage WHERE parent_id = ?
               UNION ALL
               SELECT p.child_id FROM parentage p
               INNER JOIN desc_tree dt ON p.parent_id = dt.id
           )
           SELECT id FROM desc_tree"#,
    )
    .bind(ancestor_id)
    .fetch_all(pool)
    .await?;

    let mut cats = Vec::new();
    for row in rows {
        let id: String = row.try_get("id").map_err(|e| AppError::Internal(e.to_string()))?;
        cats.push(fetch_cat(pool, &id).await?);
    }
    Ok(cats)
}
