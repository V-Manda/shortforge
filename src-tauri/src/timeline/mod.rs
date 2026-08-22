use crate::models::Timeline;
pub fn validate(t: &Timeline) -> Result<(), String> {
    if t.duration <= 0.0 || t.fps <= 0.0 {
        return Err("timeline duration and fps must be positive".into());
    }
    if t.resolution
        .split_once('x')
        .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
        .is_none()
    {
        return Err("invalid timeline resolution".into());
    }
    if t.video.is_empty() {
        return Err("timeline requires gameplay video".into());
    }
    if t.music.fade_in != 1.0 || t.music.fade_out != 2.0 {
        return Err("V1 music fades must be 1s/2s".into());
    }
    for c in &t.video {
        if c.clip_end <= c.clip_start || c.timeline_start < 0.0 {
            return Err("invalid video clip timing".into());
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::*;
    #[test]
    fn rejects_empty_video() {
        let t = Timeline {
            project_id: 1,
            duration: 60.,
            resolution: "1080x1920".into(),
            fps: 30.,
            video: vec![],
            voice: VoiceTrack {
                filepath: "v.wav".into(),
                timeline_start: 0.,
            },
            music: MusicTrack {
                asset_id: 1,
                filepath: "m.mp3".into(),
                volume: 0.25,
                fade_in: 1.,
                fade_out: 2.,
            },
            captions: vec![],
        };
        assert!(validate(&t).is_err())
    }
}
