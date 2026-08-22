use crate::{
    groq::GeneratedScript,
    models::{NewProject, Project, ProjectStatus, Script},
};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::{path::Path, sync::Mutex};

pub struct Database(pub Mutex<Connection>);

const MIGRATION_1: &str = r#"
CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL);
INSERT INTO schema_version(version) SELECT 0 WHERE NOT EXISTS(SELECT 1 FROM schema_version);
CREATE TABLE projects (id INTEGER PRIMARY KEY AUTOINCREMENT,name TEXT NOT NULL,topic TEXT NOT NULL,category TEXT,status TEXT NOT NULL,target_duration INTEGER NOT NULL CHECK(target_duration > 0),current_script_id INTEGER,current_render_id INTEGER,created_at TEXT NOT NULL,updated_at TEXT NOT NULL,FOREIGN KEY(current_script_id) REFERENCES scripts(id),FOREIGN KEY(current_render_id) REFERENCES renders(id));
CREATE INDEX idx_projects_status ON projects(status);
CREATE TABLE scripts (id INTEGER PRIMARY KEY AUTOINCREMENT,project_id INTEGER NOT NULL,provider TEXT NOT NULL,prompt TEXT NOT NULL,content TEXT NOT NULL,summary TEXT,keywords TEXT,created_at TEXT NOT NULL,FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE);
CREATE INDEX idx_scripts_project ON scripts(project_id);
CREATE TABLE jobs (id INTEGER PRIMARY KEY AUTOINCREMENT,project_id INTEGER NOT NULL,status TEXT NOT NULL,current_stage TEXT,progress INTEGER CHECK(progress BETWEEN 0 AND 100),error_message TEXT,started_at TEXT,finished_at TEXT,FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE);
CREATE TABLE assets (id INTEGER PRIMARY KEY AUTOINCREMENT,type TEXT NOT NULL,filename TEXT NOT NULL,filepath TEXT NOT NULL UNIQUE,checksum TEXT NOT NULL,duration REAL,width INTEGER,height INTEGER,fps REAL,last_used_at TEXT,times_used INTEGER DEFAULT 0,created_at TEXT NOT NULL);
CREATE INDEX idx_assets_type ON assets(type); CREATE INDEX idx_assets_checksum ON assets(checksum);
CREATE TABLE gameplay_usage (id INTEGER PRIMARY KEY AUTOINCREMENT,project_id INTEGER,asset_id INTEGER NOT NULL,clip_start REAL NOT NULL,clip_end REAL NOT NULL CHECK(clip_end > clip_start),created_at TEXT NOT NULL,FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE SET NULL,FOREIGN KEY(asset_id) REFERENCES assets(id));
CREATE INDEX idx_gameplay_usage_asset ON gameplay_usage(asset_id);
CREATE TABLE renders (id INTEGER PRIMARY KEY AUTOINCREMENT,project_id INTEGER,filename TEXT NOT NULL,filepath TEXT NOT NULL,resolution TEXT NOT NULL,fps REAL NOT NULL,duration REAL NOT NULL,filesize INTEGER NOT NULL,created_at TEXT NOT NULL,FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE SET NULL);
CREATE TABLE logs (id INTEGER PRIMARY KEY AUTOINCREMENT,level TEXT NOT NULL,source TEXT NOT NULL,message TEXT NOT NULL,created_at TEXT NOT NULL);
UPDATE schema_version SET version=1;
"#;

impl Database {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let mut c = Connection::open(path).map_err(|e| e.to_string())?;
        c.pragma_update(None, "foreign_keys", "ON")
            .map_err(|e| e.to_string())?;
        c.pragma_update(None, "journal_mode", "WAL")
            .map_err(|e| e.to_string())?;
        let version: i64 = c
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if version < 1 {
            let tx = c.transaction().map_err(|e| e.to_string())?;
            tx.execute_batch(MIGRATION_1).map_err(|e| e.to_string())?;
            tx.pragma_update(None, "user_version", 1)
                .map_err(|e| e.to_string())?;
            tx.commit().map_err(|e| e.to_string())?;
        }
        Ok(Self(Mutex::new(c)))
    }
    pub fn create_project(&self, n: &NewProject) -> Result<Project, String> {
        if n.name.trim().is_empty() || n.topic.trim().is_empty() || n.target_duration <= 0 {
            return Err("name, topic, and a positive target duration are required".into());
        }
        let now = Utc::now().to_rfc3339();
        let c = self.0.lock().map_err(|_| "database lock poisoned")?;
        c.execute("INSERT INTO projects(name,topic,category,status,target_duration,created_at,updated_at) VALUES(?1,?2,?3,'Draft',?4,?5,?5)",params![n.name.trim(),n.topic.trim(),n.category,n.target_duration,now]).map_err(|e|e.to_string())?;
        self.get_project_locked(&c, c.last_insert_rowid())?
            .ok_or("project insert failed".into())
    }
    fn get_project_locked(&self, c: &Connection, id: i64) -> Result<Option<Project>, String> {
        c.query_row("SELECT id,name,topic,category,status,target_duration,current_script_id,current_render_id,created_at,updated_at FROM projects WHERE id=?1",[id],|r|Ok(Project{id:r.get(0)?,name:r.get(1)?,topic:r.get(2)?,category:r.get(3)?,status:r.get(4)?,target_duration:r.get(5)?,current_script_id:r.get(6)?,current_render_id:r.get(7)?,created_at:r.get(8)?,updated_at:r.get(9)?})).optional().map_err(|e|e.to_string())
    }
    pub fn get_project(&self, id: i64) -> Result<Option<Project>, String> {
        let c = self.0.lock().map_err(|_| "database lock poisoned")?;
        self.get_project_locked(&c, id)
    }
    pub fn projects(&self) -> Result<Vec<Project>, String> {
        let c = self.0.lock().map_err(|_| "database lock poisoned")?;
        let mut s=c.prepare("SELECT id,name,topic,category,status,target_duration,current_script_id,current_render_id,created_at,updated_at FROM projects ORDER BY created_at DESC").map_err(|e|e.to_string())?;
        let rows = s
            .query_map([], |r| {
                Ok(Project {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    topic: r.get(2)?,
                    category: r.get(3)?,
                    status: r.get(4)?,
                    target_duration: r.get(5)?,
                    current_script_id: r.get(6)?,
                    current_render_id: r.get(7)?,
                    created_at: r.get(8)?,
                    updated_at: r.get(9)?,
                })
            })
            .map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())
    }
    pub fn delete_project(&self, id: i64) -> Result<bool, String> {
        let c = self.0.lock().map_err(|_| "database lock poisoned")?;
        c.execute("DELETE FROM projects WHERE id=?1", [id])
            .map(|n| n > 0)
            .map_err(|e| e.to_string())
    }

    pub fn active_script(&self, project_id: i64) -> Result<Option<Script>, String> {
        let c = self.0.lock().map_err(|_| "database lock poisoned")?;
        c.query_row("SELECT s.id,s.project_id,s.provider,s.prompt,s.content,s.summary,s.keywords,s.created_at FROM scripts s JOIN projects p ON p.current_script_id=s.id WHERE p.id=?1", [project_id], script_row).optional().map_err(|e| e.to_string())
    }

    pub fn script_history(&self, project_id: i64) -> Result<Vec<Script>, String> {
        let c = self.0.lock().map_err(|_| "database lock poisoned")?;
        let mut statement = c.prepare("SELECT id,project_id,provider,prompt,content,summary,keywords,created_at FROM scripts WHERE project_id=?1 ORDER BY created_at DESC,id DESC").map_err(|e|e.to_string())?;
        let scripts = statement
            .query_map([project_id], script_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        Ok(scripts)
    }

    pub fn persist_script(
        &self,
        project_id: i64,
        generated: &GeneratedScript,
    ) -> Result<(Project, Script), String> {
        let mut c = self.0.lock().map_err(|_| "database lock poisoned")?;
        let tx = c.transaction().map_err(|e| e.to_string())?;
        let exists: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM projects WHERE id=?1)",
                [project_id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        if !exists {
            return Err("project not found".into());
        }
        let now = Utc::now().to_rfc3339();
        let keywords = serde_json::to_string(&generated.keywords).map_err(|e| e.to_string())?;
        tx.execute("INSERT INTO scripts(project_id,provider,prompt,content,summary,keywords,created_at) VALUES(?1,'Groq',?2,?3,?4,?5,?6)", params![project_id,generated.prompt,generated.content,generated.summary,keywords,now]).map_err(|e|e.to_string())?;
        let script_id = tx.last_insert_rowid();
        let changed = tx
            .execute(
                "UPDATE projects SET current_script_id=?1,status=?2,updated_at=?3 WHERE id=?4",
                params![
                    script_id,
                    ProjectStatus::ScriptReady.as_str(),
                    now,
                    project_id
                ],
            )
            .map_err(|e| e.to_string())?;
        if changed != 1 {
            return Err("project update failed".into());
        }
        tx.commit().map_err(|e| e.to_string())?;
        drop(c);
        let project = self.get_project(project_id)?.ok_or("project not found")?;
        let script = self
            .active_script(project_id)?
            .ok_or("active script not found")?;
        Ok((project, script))
    }
}

fn script_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Script> {
    let encoded: Option<String> = row.get(6)?;
    Ok(Script {
        id: row.get(0)?,
        project_id: row.get(1)?,
        provider: row.get(2)?,
        prompt: row.get(3)?,
        content: row.get(4)?,
        summary: row.get(5)?,
        keywords: encoded
            .and_then(|v| serde_json::from_str(&v).ok())
            .unwrap_or_default(),
        created_at: row.get(7)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migration_and_project_roundtrip() {
        let d = Database::open(Path::new(":memory:")).unwrap();
        let p = d
            .create_project(&NewProject {
                name: "Test".into(),
                topic: "Topic".into(),
                category: None,
                target_duration: 60,
            })
            .unwrap();
        assert_eq!(p.status, "Draft");
        assert_eq!(d.projects().unwrap().len(), 1);
        assert!(d.delete_project(p.id).unwrap());
    }

    fn generated(content: &str) -> GeneratedScript {
        GeneratedScript {
            prompt: "prompt".into(),
            content: content.into(),
            summary: None,
            keywords: vec!["keyword".into()],
        }
    }

    #[test]
    fn scripts_are_immutable_and_pointer_advances() {
        let d = Database::open(Path::new(":memory:")).unwrap();
        let p = d
            .create_project(&NewProject {
                name: "Test".into(),
                topic: "Topic".into(),
                category: None,
                target_duration: 60,
            })
            .unwrap();
        let (_, first) = d.persist_script(p.id, &generated("first")).unwrap();
        let (project, second) = d.persist_script(p.id, &generated("second")).unwrap();
        assert_eq!(project.status, "Script Ready");
        assert_eq!(project.current_script_id, Some(second.id));
        assert_ne!(first.id, second.id);
        assert_eq!(d.script_history(p.id).unwrap().len(), 2);
    }

    #[test]
    fn missing_project_rolls_back_script_insert() {
        let d = Database::open(Path::new(":memory:")).unwrap();
        assert!(d.persist_script(999, &generated("nope")).is_err());
        let count: i64 =
            d.0.lock()
                .unwrap()
                .query_row("SELECT COUNT(*) FROM scripts", [], |r| r.get(0))
                .unwrap();
        assert_eq!(count, 0);
    }
}
