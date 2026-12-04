use crate::{
    db::{DbPool, row_get_i32, row_get_i64, row_get_opt_i64},
    error::AppError,
    usuarios::model::{ActualizarUsuarioRequest, CrearUsuarioRequest, Usuario},
};
use sqlx::Row;

pub struct UsuarioRepo;

/// Si el INSERT/UPDATE choca con la llave única del teléfono (dos altas al mismo
/// tiempo), responde 409 en lugar de un error de base de datos.
fn error_telefono(e: sqlx::Error) -> AppError {
    let unica = e
        .as_database_error()
        .is_some_and(|d| d.is_unique_violation() && d.message().contains("UK_USUARIOS_TELEFONO"));
    if unica {
        AppError::Conflict("El teléfono ya está registrado para otro usuario".to_string())
    } else {
        AppError::Database(e)
    }
}

impl UsuarioRepo {
    pub async fn buscar_por_id(pool: &DbPool, id: i64) -> Result<Option<Usuario>, AppError> {
        let row = sqlx::query(
            r#"
            SELECT id_usuarios, id_roles, nombre, apellido_paterno, apellido_materno, telefono, contrasena, estado
            FROM usuarios
            WHERE id_usuarios = ?
            "#,
        )
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(AppError::Database)?;

        Ok(row.map(|r| Usuario {
            id_usuarios: row_get_i64(&r, "id_usuarios"),
            id_roles: row_get_i32(&r, "id_roles"),
            nombre: r.get("nombre"),
            apellido_paterno: r.get("apellido_paterno"),
            apellido_materno: r.get("apellido_materno"),
            telefono: row_get_opt_i64(&r, "telefono"),
            contrasena: r.get("contrasena"),
            estado: r.get("estado"),
        }))
    }

    pub async fn listar_todos(pool: &DbPool) -> Result<Vec<Usuario>, AppError> {
        let rows = sqlx::query(
            r#"
            SELECT id_usuarios, id_roles, nombre, apellido_paterno, apellido_materno, telefono, contrasena, estado
            FROM usuarios
            ORDER BY id_usuarios ASC
            "#,
        )
        .fetch_all(pool)
        .await
        .map_err(AppError::Database)?;

        let usuarios = rows
            .into_iter()
            .map(|r| Usuario {
                id_usuarios: row_get_i64(&r, "id_usuarios"),
                id_roles: row_get_i32(&r, "id_roles"),
                nombre: r.get("nombre"),
                apellido_paterno: r.get("apellido_paterno"),
                apellido_materno: r.get("apellido_materno"),
                telefono: row_get_opt_i64(&r, "telefono"),
                contrasena: r.get("contrasena"),
                estado: r.get("estado"),
            })
            .collect();

        Ok(usuarios)
    }

    pub async fn existe(pool: &DbPool, id: i64) -> Result<bool, AppError> {
        let row = sqlx::query("SELECT id_usuarios FROM usuarios WHERE id_usuarios = ?")
            .bind(id)
            .fetch_optional(pool)
            .await
            .map_err(AppError::Database)?;

        Ok(row.is_some())
    }

    /// Usuario (activo o dado de baja) que ya tiene ese teléfono, sin contar a `excepto`.
    pub async fn telefono_en_uso(pool: &DbPool, telefono: i64, excepto: Option<i64>) -> Result<Option<i64>, AppError> {
        let row = sqlx::query("SELECT id_usuarios FROM usuarios WHERE telefono = ? AND id_usuarios <> ? LIMIT 1")
            .bind(telefono)
            .bind(excepto.unwrap_or(0))
            .fetch_optional(pool)
            .await
            .map_err(AppError::Database)?;
        Ok(row.map(|r| row_get_i64(&r, "id_usuarios")))
    }

    pub async fn crear(pool: &DbPool, req: &CrearUsuarioRequest) -> Result<(), AppError> {
        sqlx::query(
            r#"
            INSERT INTO usuarios (id_usuarios, id_roles, nombre, apellido_paterno, apellido_materno, telefono, contrasena)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(req.id_usuarios)
        .bind(req.id_roles)
        .bind(&req.nombre)
        .bind(&req.apellido_paterno)
        .bind(&req.apellido_materno)
        .bind(req.telefono)
        .bind(&req.contrasena)
        .execute(pool)
        .await
        .map_err(error_telefono)?;

        Ok(())
    }

    pub async fn actualizar(
        pool: &DbPool,
        id: i64,
        actual: &Usuario,
        req: &ActualizarUsuarioRequest,
    ) -> Result<Usuario, AppError> {
        let nuevo_rol = req.id_roles.unwrap_or(actual.id_roles);
        let nuevo_nombre = req.nombre.clone().unwrap_or_else(|| actual.nombre.clone());
        let nuevo_paterno = req
            .apellido_paterno
            .clone()
            .or_else(|| actual.apellido_paterno.clone());
        let nuevo_materno = req
            .apellido_materno
            .clone()
            .or_else(|| actual.apellido_materno.clone());
        let nuevo_tel = req.telefono.or(actual.telefono);
        let nueva_pass = req
            .contrasena
            .clone()
            .unwrap_or_else(|| actual.contrasena.clone());
        let nuevo_estado = req.estatus.unwrap_or(actual.estado);

        sqlx::query(
            r#"
            UPDATE usuarios
            SET id_roles = ?, nombre = ?, apellido_paterno = ?, apellido_materno = ?, telefono = ?, contrasena = ?, estado = ?
            WHERE id_usuarios = ?
            "#,
        )
        .bind(nuevo_rol)
        .bind(&nuevo_nombre)
        .bind(&nuevo_paterno)
        .bind(&nuevo_materno)
        .bind(nuevo_tel)
        .bind(&nueva_pass)
        .bind(nuevo_estado)
        .bind(id)
        .execute(pool)
        .await
        .map_err(error_telefono)?;

        Ok(Usuario {
            id_usuarios: id,
            id_roles: nuevo_rol,
            nombre: nuevo_nombre,
            apellido_paterno: nuevo_paterno,
            apellido_materno: nuevo_materno,
            telefono: nuevo_tel,
            contrasena: nueva_pass,
            estado: nuevo_estado,
        })
    }

    pub async fn eliminar(pool: &DbPool, id: i64) -> Result<bool, AppError> {
        let res = sqlx::query(
            r#"
                UPDATE usuarios
                SET estado = FALSE
                WHERE id_usuarios = ?
                "#,
        )
        .bind(id)
        .execute(pool)
        .await
        .map_err(AppError::Database)?;

        Ok(res.rows_affected() > 0)
    }
pub async fn contar_activos_por_rol(pool: &DbPool, id_rol: i32) -> Result<i64, AppError> {
        let row = sqlx::query(
            r#"
            SELECT COUNT(*) AS total
            FROM usuarios
            WHERE id_roles = ? AND estado = TRUE
            "#,
        )
        .bind(id_rol)
        .fetch_one(pool)
        .await
        .map_err(AppError::Database)?;

        Ok(row_get_i64(&row, "total"))
    }

}
