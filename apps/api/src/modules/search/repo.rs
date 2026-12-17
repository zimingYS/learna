use sqlx::PgPool;
use uuid::Uuid;

use super::model::SearchResultItem;

const SEARCH_LIMIT: i64 = 200;

/// Run the global keyword search across the six V0.2 entity types.
pub async fn search(
    pool: &PgPool,
    user_id: Uuid,
    pattern: &str,
    project_id: Option<Uuid>,
    tag_id: Option<Uuid>,
    types: Option<Vec<String>>,
) -> Result<Vec<SearchResultItem>, sqlx::Error> {
    sqlx::query_as::<_, SearchResultItem>(
        r#"
        SELECT entity_type, id, project_id, project_name, title, snippet, updated_at
        FROM (
            SELECT
                'project'::text AS entity_type,
                p.id AS id,
                p.id AS project_id,
                p.name AS project_name,
                p.name AS title,
                LEFT(p.description, 240) AS snippet,
                p.updated_at AS updated_at
            FROM projects p
            WHERE p.user_id = $1
              AND (p.name ILIKE $2 ESCAPE '\' OR p.description ILIKE $2 ESCAPE '\')
              AND ($3::uuid IS NULL OR p.id = $3)
              AND (
                  $4::uuid IS NULL
                  OR EXISTS (
                      SELECT 1 FROM tag_links tl
                      WHERE tl.user_id = $1
                        AND tl.tag_id = $4
                        AND tl.entity_type = 'project'
                        AND tl.entity_id = p.id
                  )
              )

            UNION ALL

            SELECT
                'stage'::text,
                s.id,
                s.project_id,
                p.name,
                s.name,
                LEFT(s.description, 240),
                s.updated_at
            FROM stages s
            JOIN projects p ON p.id = s.project_id AND p.user_id = $1
            WHERE s.user_id = $1
              AND (s.name ILIKE $2 ESCAPE '\' OR s.description ILIKE $2 ESCAPE '\')
              AND ($3::uuid IS NULL OR s.project_id = $3)
              AND (
                  $4::uuid IS NULL
                  OR EXISTS (
                      SELECT 1 FROM tag_links tl
                      WHERE tl.user_id = $1
                        AND tl.tag_id = $4
                        AND tl.entity_type = 'stage'
                        AND tl.entity_id = s.id
                  )
              )

            UNION ALL

            SELECT
                'goal'::text,
                g.id,
                g.project_id,
                p.name,
                g.title,
                LEFT(g.description, 240),
                g.updated_at
            FROM goals g
            JOIN projects p ON p.id = g.project_id AND p.user_id = $1
            WHERE g.user_id = $1
              AND (g.title ILIKE $2 ESCAPE '\' OR g.description ILIKE $2 ESCAPE '\')
              AND ($3::uuid IS NULL OR g.project_id = $3)
              AND (
                  $4::uuid IS NULL
                  OR EXISTS (
                      SELECT 1 FROM tag_links tl
                      WHERE tl.user_id = $1
                        AND tl.tag_id = $4
                        AND tl.entity_type = 'goal'
                        AND tl.entity_id = g.id
                  )
              )

            UNION ALL

            SELECT
                'task'::text,
                t.id,
                t.project_id,
                p.name,
                t.title,
                LEFT(t.notes, 240),
                t.updated_at
            FROM tasks t
            JOIN projects p ON p.id = t.project_id AND p.user_id = $1
            WHERE t.user_id = $1
              AND (t.title ILIKE $2 ESCAPE '\' OR t.notes ILIKE $2 ESCAPE '\')
              AND ($3::uuid IS NULL OR t.project_id = $3)
              AND (
                  $4::uuid IS NULL
                  OR EXISTS (
                      SELECT 1 FROM tag_links tl
                      WHERE tl.user_id = $1
                        AND tl.tag_id = $4
                        AND tl.entity_type = 'task'
                        AND tl.entity_id = t.id
                  )
              )

            UNION ALL

            SELECT
                'record_entry'::text,
                e.id,
                e.project_id,
                p.name,
                LEFT(e.content, 80),
                LEFT(e.content, 240),
                e.updated_at
            FROM record_entries e
            JOIN record_sessions rs ON rs.id = e.session_id
            JOIN projects p ON p.id = e.project_id AND p.user_id = $1
            WHERE rs.user_id = $1
              AND e.content ILIKE $2 ESCAPE '\'
              AND ($3::uuid IS NULL OR e.project_id = $3)
              AND (
                  $4::uuid IS NULL
                  OR EXISTS (
                      SELECT 1 FROM tag_links tl
                      WHERE tl.user_id = $1
                        AND tl.tag_id = $4
                        AND tl.entity_type = 'record_entry'
                        AND tl.entity_id = e.id
                  )
              )

            UNION ALL

            SELECT
                'kb_document'::text,
                d.id,
                d.project_id,
                p.name,
                d.title,
                LEFT(d.content_md, 240),
                d.updated_at
            FROM kb_documents d
            JOIN projects p ON p.id = d.project_id AND p.user_id = $1
            WHERE d.user_id = $1
              AND (d.title ILIKE $2 ESCAPE '\' OR d.content_md ILIKE $2 ESCAPE '\')
              AND ($3::uuid IS NULL OR d.project_id = $3)
              AND (
                  $4::uuid IS NULL
                  OR EXISTS (
                      SELECT 1 FROM tag_links tl
                      WHERE tl.user_id = $1
                        AND tl.tag_id = $4
                        AND tl.entity_type = 'kb_document'
                        AND tl.entity_id = d.id
                  )
              )
        ) results
        WHERE ($5::text[] IS NULL OR entity_type = ANY($5))
        ORDER BY updated_at DESC, entity_type ASC, id ASC
        LIMIT $6
        "#,
    )
    .bind(user_id)
    .bind(pattern)
    .bind(project_id)
    .bind(tag_id)
    .bind(types)
    .bind(SEARCH_LIMIT)
    .fetch_all(pool)
    .await
}
