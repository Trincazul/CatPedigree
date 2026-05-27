use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::domain::{Cat, CatFilter, NewCatInput, UpdateCatInput};
use crate::genetics::genotype::Sex;
use crate::AppError;

fn parse_row(row: &sqlx::sqlite::SqliteRow) -> Result<Cat, AppError> {
    let sex_str: String = row.try_get("sex").map_err(|e| AppError::Internal(e.to_string()))?;
    let sex = match sex_str.as_str() {
        "male" => Sex::Male,
        "female" => Sex::Female,
        other => return Err(AppError::Internal(format!("unknown sex: {other}"))),
    };
    let genotype_json: String = row.try_get("genotype_json").map_err(|e| AppError::Internal(e.to_string()))?;
    let genotype = serde_json::from_str(&genotype_json)
        .map_err(|e| AppError::Internal(format!("deserialize genotype: {e}")))?;

    Ok(Cat {
        id: row.try_get("id").map_err(|e| AppError::Internal(e.to_string()))?,
        name: row.try_get("name").map_err(|e| AppError::Internal(e.to_string()))?,
        sex,
        birth_date: row.try_get("birth_date").map_err(|e| AppError::Internal(e.to_string()))?,
        breed_code: row.try_get("breed_code").map_err(|e| AppError::Internal(e.to_string()))?,
        registration_number: row.try_get("registration_number").map_err(|e| AppError::Internal(e.to_string()))?,
        genotype,
        notes: row.try_get("notes").map_err(|e| AppError::Internal(e.to_string()))?,
        created_at: row.try_get("created_at").map_err(|e| AppError::Internal(e.to_string()))?,
        updated_at: row.try_get("updated_at").map_err(|e| AppError::Internal(e.to_string()))?,
    })
}

const SELECT_COLS: &str = r#"
    id, name, sex, birth_date, breed_code,
    registration_number, genotype_json, notes, created_at, updated_at
"#;

pub async fn insert_cat(pool: &SqlitePool, input: NewCatInput) -> Result<Cat, AppError> {
    let id = Uuid::new_v4().to_string();
    let sex_str = match input.sex {
        Sex::Male => "male",
        Sex::Female => "female",
    };
    let genotype_json = serde_json::to_string(&input.genotype)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO cats (id, name, sex, birth_date, breed_code, registration_number, genotype_json, notes)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&input.name)
    .bind(sex_str)
    .bind(&input.birth_date)
    .bind(&input.breed_code)
    .bind(&input.registration_number)
    .bind(&genotype_json)
    .bind(&input.notes)
    .execute(pool)
    .await?;

    fetch_cat(pool, &id).await
}

pub async fn fetch_cat(pool: &SqlitePool, id: &str) -> Result<Cat, AppError> {
    let row = sqlx::query(&format!("SELECT {SELECT_COLS} FROM cats WHERE id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound { id: id.to_string() })?;

    parse_row(&row)
}

pub async fn fetch_all_cats(
    pool: &SqlitePool,
    filter: Option<CatFilter>,
) -> Result<Vec<Cat>, AppError> {
    let mut sql = format!("SELECT {SELECT_COLS} FROM cats WHERE 1=1");
    let mut args: Vec<String> = Vec::new();

    if let Some(ref f) = filter {
        if let Some(sex) = &f.sex {
            sql.push_str(" AND sex = ?");
            args.push(match sex { Sex::Male => "male", Sex::Female => "female" }.to_string());
        }
        if let Some(breed) = &f.breed_code {
            sql.push_str(" AND breed_code = ?");
            args.push(breed.clone());
        }
        if let Some(name) = &f.name_contains {
            sql.push_str(" AND name LIKE ?");
            args.push(format!("%{name}%"));
        }
    }
    sql.push_str(" ORDER BY name ASC");

    let mut q = sqlx::query(&sql);
    for arg in &args {
        q = q.bind(arg);
    }

    let rows = q.fetch_all(pool).await?;
    rows.iter().map(parse_row).collect()
}

pub async fn update_cat(
    pool: &SqlitePool,
    id: &str,
    input: UpdateCatInput,
) -> Result<Cat, AppError> {
    let existing = fetch_cat(pool, id).await?;

    let name = input.name.unwrap_or(existing.name);
    let birth_date = input.birth_date.or(existing.birth_date);
    let breed_code = input.breed_code.unwrap_or(existing.breed_code);
    let registration_number = input.registration_number.or(existing.registration_number);
    let notes = input.notes.or(existing.notes);
    let genotype = input.genotype.unwrap_or(existing.genotype);
    let genotype_json =
        serde_json::to_string(&genotype).map_err(|e| AppError::Internal(e.to_string()))?;

    sqlx::query(
        "UPDATE cats SET name=?, birth_date=?, breed_code=?, registration_number=?,
         genotype_json=?, notes=?, updated_at=datetime('now') WHERE id=?",
    )
    .bind(&name)
    .bind(&birth_date)
    .bind(&breed_code)
    .bind(&registration_number)
    .bind(&genotype_json)
    .bind(&notes)
    .bind(id)
    .execute(pool)
    .await?;

    fetch_cat(pool, id).await
}

pub async fn delete_cat(pool: &SqlitePool, id: &str) -> Result<(), AppError> {
    let affected = sqlx::query("DELETE FROM cats WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected();

    if affected == 0 {
        Err(AppError::NotFound { id: id.to_string() })
    } else {
        Ok(())
    }
}
