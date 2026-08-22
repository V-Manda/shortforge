import asyncio
from pathlib import Path
from ..providers.interface import provider_for
from ..schemas.models import ScriptRequest, ScriptResult, VoiceRequest, CaptionRequest, FileResult, CaptionResult, CaptionItem

async def generate_script(req: ScriptRequest) -> ScriptResult:
    prompt=f"Write a compelling {req.target_duration}-second short-form video narration about {req.topic}. Return narration only."
    content=await provider_for(req.provider).generate(prompt, req.api_key, req.model)
    words=[w.strip(".,!?;:").lower() for w in content.split() if len(w)>5]
    return ScriptResult(provider=req.provider.title(),prompt=prompt,content=content,summary=content[:180],keywords=list(dict.fromkeys(words))[:8])

async def generate_voice(req: VoiceRequest) -> FileResult:
    output=Path(req.output_path).resolve(); output.parent.mkdir(parents=True,exist_ok=True)
    proc=await asyncio.create_subprocess_exec(req.engine_path,"--text",req.text,"--output",str(output),stdout=asyncio.subprocess.PIPE,stderr=asyncio.subprocess.PIPE)
    _,err=await proc.communicate()
    if proc.returncode: raise RuntimeError(f"Kokoro failed: {err.decode(errors='replace')[-1000:]}")
    if not output.is_file(): raise RuntimeError("Kokoro did not produce an output file")
    return FileResult(filepath=str(output))

async def generate_captions(req: CaptionRequest) -> CaptionResult:
    output=Path(req.output_path).resolve(); output.parent.mkdir(parents=True,exist_ok=True)
    proc=await asyncio.create_subprocess_exec(req.engine_path,req.audio_path,"--output_format","srt","--output_dir",str(output.parent),stdout=asyncio.subprocess.PIPE,stderr=asyncio.subprocess.PIPE)
    _,err=await proc.communicate()
    if proc.returncode: raise RuntimeError(f"Whisper failed: {err.decode(errors='replace')[-1000:]}")
    produced=output if output.exists() else output.parent/(Path(req.audio_path).stem+".srt")
    if not produced.exists(): raise RuntimeError("Whisper did not produce captions")
    return CaptionResult(filepath=str(produced),captions=parse_srt(produced.read_text(encoding="utf-8")))

def parse_srt(text: str) -> list[CaptionItem]:
    result=[]
    for block in text.replace("\r","").strip().split("\n\n"):
        lines=block.splitlines()
        if len(lines)<3 or " --> " not in lines[1]: continue
        a,b=lines[1].split(" --> "); result.append(CaptionItem(text=" ".join(lines[2:]),start=_seconds(a),end=_seconds(b)))
    return result

def _seconds(value:str)->float:
    h,m,s=value.replace(",",".").split(":"); return int(h)*3600+int(m)*60+float(s)
