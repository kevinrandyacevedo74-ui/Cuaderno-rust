// Android 10+ publishes a pending item in MediaStore. Only Android 8/9 need the
// legacy permission, and only when the user explicitly requests a download.
use crate::pdf::Document;
use android_activity::AndroidApp;
use jni::{
    Env, JavaVM,
    errors::Result as JniResult,
    jni_sig as sig, jni_str as j,
    objects::{JObject, JString, JValue as V},
    refs::Global,
};
use std::{
    fs::{self, File},
    io::{self, BufWriter},
    os::fd::FromRawFd,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

type Outcome = Result<String, String>;
const FAILED: &str = "No se pudo guardar. Revisa el espacio.";
pub fn export(app: &AndroidApp, doc: Document) -> Outcome {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let filename = format!("{} - {stamp}.pdf", doc.name);
    let attempt = JavaVM::singleton().and_then(|vm| {
        vm.attach_current_thread(|env| {
            let ptr = app.activity_as_ptr().cast();
            // AndroidApp owns this global reference throughout the call.
            let activity = unsafe { env.as_cast_raw::<Global<JObject>>(&ptr)? };
            let sdk = env
                .get_static_field(j!("android/os/Build$VERSION"), j!("SDK_INT"), sig!("I"))?
                .i()?;
            if sdk >= 29 {
                scoped(env, &activity, &doc, &filename)
            } else {
                legacy(env, &activity, &doc, &filename)
            }
        })
    });
    attempt.unwrap_or_else(|e| {
        log::error!("Exportar PDF: {e}");
        Err(FAILED.into())
    })
}

fn write(file: File, doc: &Document) -> io::Result<()> {
    doc.write(BufWriter::new(&file))?;
    file.sync_all()
}
fn legacy(env: &mut Env, activity: &JObject, doc: &Document, name: &str) -> JniResult<Outcome> {
    let permission = env.new_string("android.permission.WRITE_EXTERNAL_STORAGE")?;
    if env
        .call_method(
            activity,
            j!("checkSelfPermission"),
            sig!("(Ljava/lang/String;)I"),
            &[V::Object(&permission)],
        )?
        .i()?
        != 0
    {
        let list = env.new_object_array(1, j!("java/lang/String"), &permission)?;
        env.call_method(
            activity,
            j!("requestPermissions"),
            sig!("([Ljava/lang/String;I)V"),
            &[V::Object(&list), V::Int(42)],
        )?;
        return Ok(Err("Autoriza el acceso y vuelve a exportar.".into()));
    }
    let dir = env.new_string("Download")?;
    let file = env
        .call_static_method(
            j!("android/os/Environment"),
            j!("getExternalStoragePublicDirectory"),
            sig!("(Ljava/lang/String;)Ljava/io/File;"),
            &[V::Object(&dir)],
        )?
        .l()?;
    let path = env
        .call_method(
            &file,
            j!("getAbsolutePath"),
            sig!("()Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    let folder = PathBuf::from(env.cast_local::<JString>(path)?.try_to_string(env)?);
    let path = folder.join(name);
    let result = (|| -> io::Result<()> {
        fs::create_dir_all(&folder)?;
        let file = File::create_new(&path)?;
        if let Err(e) = write(file, doc) {
            let _ = fs::remove_file(&path);
            return Err(e);
        }
        Ok(())
    })();
    Ok(result.map(|_| name.to_owned()).map_err(|e| {
        log::error!("Descargas: {e}");
        FAILED.into()
    }))
}
fn set_pending(env: &mut Env, values: &JObject, flag: i32) -> JniResult<()> {
    let key = env.new_string("is_pending")?;
    let val = env
        .call_static_method(
            j!("java/lang/Integer"),
            j!("valueOf"),
            sig!("(I)Ljava/lang/Integer;"),
            &[V::Int(flag)],
        )?
        .l()?;
    env.call_method(
        values,
        j!("put"),
        sig!("(Ljava/lang/String;Ljava/lang/Integer;)V"),
        &[V::Object(&key), V::Object(&val)],
    )?;
    Ok(())
}
fn scoped(env: &mut Env, activity: &JObject, doc: &Document, name: &str) -> JniResult<Outcome> {
    let resolver = env
        .call_method(
            activity,
            j!("getContentResolver"),
            sig!("()Landroid/content/ContentResolver;"),
            &[],
        )?
        .l()?;
    let uri = env
        .get_static_field(
            j!("android/provider/MediaStore$Downloads"),
            j!("EXTERNAL_CONTENT_URI"),
            sig!("Landroid/net/Uri;"),
        )?
        .l()?;
    let values = env.new_object(j!("android/content/ContentValues"), sig!("()V"), &[])?;
    for (key, value) in [
        ("_display_name", name),
        ("mime_type", "application/pdf"),
        ("relative_path", "Download/"),
    ] {
        let (key, val) = (env.new_string(key)?, env.new_string(value)?);
        env.call_method(
            &values,
            j!("put"),
            sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
            &[V::Object(&key), V::Object(&val)],
        )?;
    }
    set_pending(env, &values, 1)?;
    let item = env
        .call_method(
            &resolver,
            j!("insert"),
            sig!("(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;"),
            &[V::Object(&uri), V::Object(&values)],
        )?
        .l()?;
    if item.is_null() {
        return Ok(Err(FAILED.into()));
    }
    let null = JObject::null();
    let publish = (|| -> JniResult<bool> {
        let mode = env.new_string("w")?;
        let descriptor = env
            .call_method(
                &resolver,
                j!("openFileDescriptor"),
                sig!("(Landroid/net/Uri;Ljava/lang/String;)Landroid/os/ParcelFileDescriptor;"),
                &[V::Object(&item), V::Object(&mode)],
            )?
            .l()?;
        let fd = env
            .call_method(&descriptor, j!("detachFd"), sig!("()I"), &[])?
            .i()?;
        if fd < 0 {
            return Ok(false);
        }
        // detachFd transfers sole ownership to the caller. File closes it on all paths.
        let file = unsafe { File::from_raw_fd(fd) };
        if let Err(e) = write(file, doc) {
            log::error!("PDF: {e}");
            return Ok(false);
        }
        env.call_method(&values, j!("clear"), sig!("()V"), &[])?;
        set_pending(env, &values, 0)?;
        Ok(env.call_method(&resolver,j!("update"),sig!("(Landroid/net/Uri;Landroid/content/ContentValues;Ljava/lang/String;[Ljava/lang/String;)I"),&[V::Object(&item),V::Object(&values),V::Object(&null),V::Object(&null)])?.i()?>0)
    })();
    if matches!(publish, Ok(true)) {
        return Ok(Ok(name.into()));
    }
    if env.exception_check() {
        env.exception_clear();
    }
    env.call_method(
        &resolver,
        j!("delete"),
        sig!("(Landroid/net/Uri;Ljava/lang/String;[Ljava/lang/String;)I"),
        &[V::Object(&item), V::Object(&null), V::Object(&null)],
    )?;
    publish?;
    Ok(Err(FAILED.into()))
}
