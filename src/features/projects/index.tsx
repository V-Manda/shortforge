import { FormEvent, useEffect, useState } from "react";
import { invokeShortForge } from "../../shared/utils";
import type { Project } from "../../shared/types";
import { useDocumentTitle } from "../../shared/hooks";
import { Link } from "react-router-dom";

export function ProjectsRoute() {
  useDocumentTitle("ShortForge - Projects");
  const [projects,setProjects]=useState<Project[]>([]),[error,setError]=useState("");
  const load=()=>invokeShortForge<Project[]>("get_projects").then(setProjects).catch(e=>setError(String(e)));
  useEffect(()=>{void load()},[]);
  async function submit(e:FormEvent<HTMLFormElement>){e.preventDefault();const d=new FormData(e.currentTarget);try{await invokeShortForge<Project>("create_project",{project:{name:d.get("name"),topic:d.get("topic"),category:d.get("category")||null,target_duration:Number(d.get("duration"))}});e.currentTarget.reset();load()}catch(e){setError(String(e))}}
  return <section><div className="page-heading"><div><p className="feature-kicker">Production</p><h1>Projects</h1></div></div>
    <div className="grid two"><form className="card form" onSubmit={submit}><h2>New project</h2><label>Name<input name="name" required/></label><label>Topic<textarea name="topic" required/></label><label>Category<input name="category"/></label><label>Duration (seconds)<input name="duration" type="number" min="1" defaultValue="60" required/></label><button>Create project</button>{error&&<p className="error">{error}</p>}</form>
    <div className="card"><h2>Project library</h2>{projects.length===0?<p className="muted">No projects yet.</p>:projects.map(p=><Link className="project-row" to={`/projects/${p.id}`} key={p.id}><div><strong>{p.name}</strong><p>{p.topic}</p></div><span className="status">{p.status}</span></Link>)}</div></div></section>;
}
