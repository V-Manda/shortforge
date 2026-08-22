import { useEffect,useState } from "react";
import { Link } from "react-router-dom";
import { invokeShortForge } from "../../shared/utils";
import type { Project } from "../../shared/types";

export function DashboardRoute() {
  const [projects,setProjects]=useState<Project[]>([]);useEffect(()=>{invokeShortForge<Project[]>("get_projects").then(setProjects).catch(()=>{})},[]);
  const completed=projects.filter(p=>p.status==="Completed").length;
  return <section><div className="hero"><p className="feature-kicker">Local creation pipeline</p><h1>Turn an idea into a finished short.</h1><p>Script, narration, gameplay, captions, and rendering—managed in one desktop workflow.</p><Link className="button" to="/projects">Create a project</Link></div><div className="metrics"><div className="card"><strong>{projects.length}</strong><span>Projects</span></div><div className="card"><strong>{completed}</strong><span>Completed</span></div><div className="card"><strong>{projects.length-completed}</strong><span>In progress</span></div></div></section>;
}
