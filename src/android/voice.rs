use super::*;
use jni::{
    Env, JavaVM,
    errors::Result as JResult,
    jni_sig as sig, jni_str as j,
    objects::{JObject, JValue as V},
    refs::Global,
};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Default)]
pub struct Voice {
    // Some(id) when recording, None when playing.
    session: Option<(Global<JObject<'static>>, Option<u128>)>,
    checked: Option<std::time::Instant>,
}
impl Voice {
    pub fn update(&mut self, app: &AndroidApp, state: &mut App) -> bool {
        let toggle = std::mem::take(&mut state.toggle_voice);
        if !toggle
            && self
                .checked
                .is_some_and(|t| t.elapsed() < Duration::from_millis(380))
        {
            return false;
        }
        self.checked = Some(std::time::Instant::now());
        let result = JavaVM::singleton().and_then(|vm| {
            vm.attach_current_thread(|env| {
                env.with_local_frame(16, |env| self.command(env, app, state, toggle))
            })
        });
        match result {
            Ok(changed) => changed,
            Err(_) => {
                self.session = None;
                state.voice = None;
                state.notice = Some("El audio no está disponible".into());
                true
            }
        }
    }
    fn command(
        &mut self,
        env: &mut Env,
        app: &AndroidApp,
        state: &mut App,
        toggle: bool,
    ) -> JResult<bool> {
        if let Some((device, id)) = self.session.take() {
            if !toggle
                && env
                    .call_method(&device, j!("isPlaying"), sig!("()Z"), &[])?
                    .z()?
            {
                self.session = Some((device, id));
                return Ok(false);
            }
            let stopped = env.call_method(&device, j!("stop"), sig!("()V"), &[]);
            let _ = env.call_method(&device, j!("release"), sig!("()V"), &[]);
            state.voice = None;
            stopped?;
            if let Some(id) = id {
                state.change();
                state.lib.edit_page().audio = Some(id);
            }
            state.notice = None;
            return Ok(true);
        }
        if !toggle {
            return Ok(false);
        }
        if let Some(id) = state.lib.page().audio {
            let path = state.dir.join(format!("voice-{id}.m4a"));
            let path = env.new_string(path.to_string_lossy())?;
            let player = env.new_object(j!("android/media/MediaPlayer"), sig!("()V"), &[])?;
            env.call_method(
                &player,
                j!("setDataSource"),
                sig!("(Ljava/lang/String;)V"),
                &[V::Object(&path)],
            )?;
            env.call_method(&player, j!("prepare"), sig!("()V"), &[])?;
            env.call_method(&player, j!("start"), sig!("()V"), &[])?;
            self.session = Some((env.new_global_ref(player)?, None));
            state.voice = Some(false);
        } else {
            let ptr = app.activity_as_ptr().cast();
            // Android owns the reference while this activity is alive.
            let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&ptr)? };
            let perm = env.new_string("android.permission.RECORD_AUDIO")?;
            if env
                .call_method(
                    &activity,
                    j!("checkSelfPermission"),
                    sig!("(Ljava/lang/String;)I"),
                    &[V::Object(&perm)],
                )?
                .i()?
                != 0
            {
                let list = env.new_object_array(1, j!("java/lang/String"), &perm)?;
                env.call_method(
                    &activity,
                    j!("requestPermissions"),
                    sig!("([Ljava/lang/String;I)V"),
                    &[V::Object(&list), V::Int(43)],
                )?;
                state.notice = Some("Con permiso, vuelve a pulsar Grabar".into());
                return Ok(true);
            }
            let id = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let path = state.dir.join(format!("voice-{id}.m4a"));
            let path = env.new_string(path.to_string_lossy())?;
            let mic = env.new_object(j!("android/media/MediaRecorder"), sig!("()V"), &[])?;
            // MIC, MPEG_4, AAC. Only start after a fresh explicit tap.
            env.call_method(&mic, j!("setAudioSource"), sig!("(I)V"), &[V::Int(1)])?;
            env.call_method(&mic, j!("setOutputFormat"), sig!("(I)V"), &[V::Int(2)])?;
            env.call_method(&mic, j!("setAudioEncoder"), sig!("(I)V"), &[V::Int(3)])?;
            env.call_method(
                &mic,
                j!("setOutputFile"),
                sig!("(Ljava/lang/String;)V"),
                &[V::Object(&path)],
            )?;
            env.call_method(&mic, j!("prepare"), sig!("()V"), &[])?;
            env.call_method(&mic, j!("start"), sig!("()V"), &[])?;
            self.session = Some((env.new_global_ref(mic)?, Some(id)));
            state.voice = Some(true);
        }
        state.notice = None;
        Ok(true)
    }
}
