import { FormEvent,useEffect,useState } from "react";
import { invokeShortForge } from "../../shared/utils";
import type { SettingsView } from "../../shared/types";

export function SettingsRoute() {
  const [settings,setSettings]=useState<SettingsView|null>(null),[feedback,setFeedback]=useState(""),[error,setError]=useState("");
  useEffect(()=>{invokeShortForge<SettingsView>("get_settings").then(setSettings).catch(e=>setError(String(e)))},[]);
  async function save(e:FormEvent<HTMLFormElement>){e.preventDefault();if(!settings)return;const form=e.currentTarget;const data=new FormData(form);setError("");setFeedback("");try{const result=await invokeShortForge<SettingsView>("update_settings",{request:{settings:{...settings,groq_key_configured:undefined,script_model:String(data.get("model"))},groq_api_key:String(data.get("key"))||null}});setSettings(result);setFeedback("Script settings saved securely.");form.reset()}catch(e){setError(String(e))}}
  return <section><div className="page-heading"><div><p className="feature-kicker">Configuration</p><h1>Settings</h1></div></div><form className="card form settings-form" onSubmit={save}><h2>Groq script generation</h2><p className={settings?.groq_key_configured?"success":"muted"}>{settings?.groq_key_configured?"● API key configured":"No API key configured"}</p><label>Groq API key<input name="key" type="password" autoComplete="new-password" placeholder={settings?.groq_key_configured?"Leave blank to keep existing key":"gsk_…"}/></label><label>Model<input name="model" required value={settings?.script_model||""} onChange={e=>settings&&setSettings({...settings,script_model:e.target.value})}/></label><button disabled={!settings}>Save securely</button>{feedback&&<p className="success">{feedback}</p>}{error&&<p className="error">{error}</p>}<hr/><h2>Later pipeline stages</h2><p className="muted">Voice: Kokoro (not available in Phase 1)<br/>Captions: Faster Whisper (not available in Phase 1)</p></form></section>;
}
