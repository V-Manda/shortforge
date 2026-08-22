use crate::models::Timeline;
use std::path::Path;
use std::process::Command;
#[expect(dead_code, reason = "renderer foundation retained for a later phase")]
pub fn ffmpeg_command(ffmpeg: &Path, t: &Timeline, output: &Path) -> Result<Command, String> {
    crate::timeline::validate(t)?;
    let clip = &t.video[0];
    let mut c = Command::new(ffmpeg);
    c.arg("-y").args(["-ss",&clip.clip_start.to_string(),"-i",&clip.filepath,"-i",&t.voice.filepath,"-stream_loop","-1","-i",&t.music.filepath,"-t",&t.duration.to_string(),"-filter_complex",&format!("[0:v]scale={}:force_original_aspect_ratio=increase,crop={}[v];[2:a]volume={},afade=t=in:st=0:d=1,afade=t=out:st={}:d=2[m];[1:a][m]amix=inputs=2:duration=first[a]",t.resolution.replace('x',":"),t.resolution.replace('x',":"),t.music.volume,(t.duration-2.).max(0.)),"-map","[v]","-map","[a]","-r",&t.fps.to_string(),"-c:v","libx264","-c:a","aac","-movflags","+faststart"]).arg(output);
    Ok(c)
}
