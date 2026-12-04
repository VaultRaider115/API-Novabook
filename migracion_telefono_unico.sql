-- ============================================================================
-- MIGRACIÓN: teléfono único por usuario
-- ----------------------------------------------------------------------------
-- Decisión del equipo (3 de diciembre de 2026): cada teléfono pertenece a un
-- solo usuario, aunque esté dado de baja. La API ya lo valida; esta llave única
-- lo garantiza también en la base. Varios usuarios sin teléfono (NULL) siguen
-- permitidos.
--
-- Aplica solo a bases creadas con una versión anterior de
-- libreria_unificada-definitivo.sql (las nuevas ya traen la llave).
-- Es idempotente: se puede correr más de una vez sin efecto adicional.
--
--   mariadb -u <usuario> -p Libreria < migracion_telefono_unico.sql
--
-- Si dos usuarios ya comparten teléfono, la llave no se puede crear: la consulta
-- de abajo los lista. Corrige o borra uno de los teléfonos y vuelve a correrla.
-- ============================================================================

USE `Libreria`;

SELECT telefono AS telefono_repetido, GROUP_CONCAT(id_usuarios ORDER BY id_usuarios) AS usuarios
  FROM usuarios
 WHERE telefono IS NOT NULL
 GROUP BY telefono
HAVING COUNT(*) > 1;

ALTER TABLE `usuarios`
  ADD UNIQUE KEY IF NOT EXISTS `UK_USUARIOS_TELEFONO` (`telefono`);
