import { useEffect,useState } from "react";
import { Link,useParams } from "react-router-dom";
import { invokeShortForge } from "../../shared/utils";
import type { Project,Script,ScriptGenerationResult } from "../../shared/types";

function message(error:unknown){if(typeof error==="object"&&error&&"message" in error)return String((error as {message:unknown}).message);return String(error)}

export function ProjectDetailRoute(){
  const id=Number(useParams().id),[project,setProject]=useState<Project|null>(null),[scripts,setScripts]=useState<Script[]>([]),[busy,setBusy]=useState(false),[error,setError]=useState("");
  const load=async()=>{try{const [p,h]=await Promise.all([invokeShortForge<Project|null>("get_project",{id}),invokeShortForge<Script[]>("get_script_history",{projectId:id})]);setProject(p);setScripts(h)}catch(e){setError(message(e))}};
  useEffect(()=>{if(Number.isInteger(id)&&id>0)void load();else setError("Invalid project ID.")},[id]);
  async function generate(){setBusy(true);setError("");try{const result=await invokeShortForge<ScriptGenerationResult>("generate_script",{projectId:id});setProject(result.project);setScripts(old=>[result.script,...old])}catch(e){setError(message(e))}finally{setBusy(false)}}
  if(!project)return <section className="card"><Link to="/projects">← Projects</Link><p className="error">{error||"Loading project…"}</p></section>;
  const active=scripts.find(s=>s.id===project.current_script_id);
  return <section><Link className="back-link" to="/projects">← Projects</Link><div className="page-heading"><div><p className="feature-kicker">Project #{project.id}</p><h1>{project.name}</h1><p className="muted">{project.topic}</p></div><span className="status">{project.status}</span></div>
    <div className="grid two"><div className="card"><h2>Project details</h2><dl><dt>Category</dt><dd>{project.category||"Uncategorised"}</dd><dt>Target</dt><dd>{project.target_duration} seconds</dd></dl><button disabled={busy} onClick={generate}>{busy?"Generating with Groq…":active?"Regenerate script":"Generate script"}</button>{error&&<p className="error">{error}</p>}<p className="muted small">Voice, captions, assets, and rendering become available in later phases.</p></div>
    <div className="card script-card"><h2>Active script</h2>{active?<><p className="script-content">{active.content}</p><small className="muted">Generated with {active.provider} · {new Date(active.created_at).toLocaleString()}</small></>:<p className="muted">Generate a script to begin this project.</p>}</div></div>
    {scripts.length>1&&<div className="card history"><h2>Script history</h2>{scripts.map(s=><details key={s.id} open={s.id===project.current_script_id}><summary>Revision #{s.id} · {new Date(s.created_at).toLocaleString()}</summary><p>{s.content}</p></details>)}</div>}
  </section>
}
