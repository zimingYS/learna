use sqlx::PgPool;
use uuid::Uuid;

use super::model::SearchResultItem;

const SEARCH_LIMIT: i64 = 200;

/// Run the global keyword search across the V0.5 entity types.
///
/// KB documents are matched against their current published version only; drafts,
/// old versions and recycle-bin documents are excluded. Archived projects are
/// excluded unless `include_archived` is explicitly set.
pub async fn search(
    pool: &PgPool,
    user_id: Uuid,
    pattern: &str,
    project_id: Option<Uuid>,
    tag_id: Option<Uuid>,
    types: Option<Vec<String>>,
    include_archived: bool,
) -> Result<Vec<SearchResultItem>, sqlx::Error> {
    sqlx::query_as::<_, SearchResultItem>(
        r#"
        SELECT entity_type, id, project_id, project_name, title, snippet, archived, updated_at
        FROM (
            SELECT
                'project'::text AS entity_type,
                p.id AS id,
                p.id AS project_id,
                p.name AS project_name,
                p.name AS title,
                LEFT(p.description, 240) AS snippet,
                p.status = 'archived' AS archived,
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
                p.status = 'archived',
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
                p.status = 'archived',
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
                p.status = 'archived',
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
                p.status = 'archived',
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
                LEFT(v.content_md, 240),
                COALESCE(p.status = 'archived', false),
                d.updated_at
            FROM kb_documents d
            JOIN kb_document_versions v ON v.id = d.current_version_id
            LEFT JOIN projects p ON p.id = d.project_id AND p.user_id = $1
            WHERE d.user_id = $1
              AND d.deleted_at IS NULL
              AND v.user_id = $1
              AND (
                  d.scope = 'public'
                  OR (d.scope = 'project' AND p.id IS NOT NULL)
              )
              AND (d.title ILIKE $2 ESCAPE '\' OR v.content_md ILIKE $2 ESCAPE '\')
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

            UNION ALL

            SELECT
                'analysis_report'::text,
                r.id,
                r.project_id,
                p.name,
                r.title,
                LEFT(r.content_md, 240),
                p.status = 'archived',
                r.updated_at
            FROM analysis_reports r
            JOIN projects p ON p.id = r.project_id AND p.user_id = $1
            WHERE r.user_id = $1
              AND (r.title ILIKE $2 ESCAPE '\' OR r.content_md ILIKE $2 ESCAPE '\')
              AND ($3::uuid IS NULL OR r.project_id = $3)
              AND (
                  $4::uuid IS NULL
                  OR EXISTS (
                      SELECT 1 FROM tag_links tl
                      WHERE tl.user_id = $1
                        AND tl.tag_id = $4
                        AND tl.entity_type = 'analysis_report'
                        AND tl.entity_id = r.id
                  )
              )

            UNION ALL

            SELECT
                'attachment'::text,
                a.id,
                a.project_id,
                p.name,
                a.file_name,
                LEFT(COALESCE(a.extracted_text, a.file_name), 240),
                COALESCE(p.status = 'archived', false),
                a.updated_at
            FROM attachments a
            LEFT JOIN projects p ON p.id = a.project_id AND p.user_id = $1
            WHERE a.user_id = $1
              AND a.deleted_at IS NULL
              AND (
                  a.file_name ILIKE $2 ESCAPE '\'
                  OR COALESCE(a.extracted_text, '') ILIKE $2 ESCAPE '\'
              )
              AND ($3::uuid IS NULL OR a.project_id = $3)
              AND (
                  $4::uuid IS NULL
                  OR EXISTS (
                      SELECT 1 FROM tag_links tl
                      WHERE tl.user_id = $1
                        AND tl.tag_id = $4
                        AND tl.entity_type = 'attachment'
                        AND tl.entity_id = a.id
                  )
              )
        ) results
        WHERE ($5::text[] IS NULL OR entity_type = ANY($5))
          AND ($6 OR NOT archived)
        ORDER BY updated_at DESC, entity_type ASC, id ASC
        LIMIT $7
        "#,
    )
    .bind(user_id)
    .bind(pattern)
    .bind(project_id)
    .bind(tag_id)
    .bind(types)
    .bind(include_archived)
    .bind(SEARCH_LIMIT)
    .fetch_all(pool)
    .await
}
